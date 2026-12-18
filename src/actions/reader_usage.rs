use std::collections::{BTreeMap, BTreeSet};
use std::mem;
use std::sync::{Mutex, PoisonError};

use laravel::container::singleton;
use laravel::context;
use laravel::db::{self, col, values};
use laravel::prelude::*;
use laravel::task;
use laravel::time::{RoundMode, Timestamp, TimestampRound, Unit};
use serde::{Deserialize, Serialize};

use crate::models::{ApiKey, SdkConnection};

/// The hidden context value a handler names its reader under.
const READER: &str = "reader";

/// Who made a request: an app through its SDK connection, or a backend through its API key.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ReaderId {
    SdkConnection(u64),
    ApiKey(u64),
}

impl ReaderId {
    /// Names the request's reader, so `count_reader_usage` counts it once the response is known.
    pub fn name(self) {
        context::add_hidden(READER, self);
    }

    /// The reader the request's handler named, if it got that far.
    pub fn named() -> Option<Self> {
        context::get_hidden(READER)
    }
}

#[derive(Default)]
struct Counts {
    requests: i64,
    unchanged: i64,
}

#[derive(Default)]
struct Pending {
    hours: BTreeMap<(ReaderId, Timestamp), Counts>,
    last_used: BTreeMap<ReaderId, Timestamp>,
}

/// This process's requests since the last flush, so a request costs a lock rather than a write.
#[derive(Default)]
pub struct UsageCounts(Mutex<Pending>);

#[singleton]
async fn usage_counts() -> laravel::Result<UsageCounts> {
    Ok(UsageCounts::default())
}

impl UsageCounts {
    /// Counts one request, `unchanged` when it was a 304.
    pub fn record(&self, reader: ReaderId, unchanged: bool) -> laravel::Result<()> {
        let now = laravel::now().timestamp();
        let hour = now.round(TimestampRound::new().smallest(Unit::Hour).mode(RoundMode::Trunc))?;

        let mut pending = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let counts = pending.hours.entry((reader, hour)).or_default();
        counts.requests += 1;
        counts.unchanged += i64::from(unchanged);
        pending.last_used.insert(reader, now);

        Ok(())
    }

    fn take(&self) -> Pending {
        mem::take(&mut *self.0.lock().unwrap_or_else(PoisonError::into_inner))
    }
}

/// The `flush-reader-usage` tick. It adds this process's counts to each hour's row, so servers
/// flushing the same hour add up rather than overwrite each other.
pub async fn flush(counts: Inject<UsageCounts>) -> laravel::Result<()> {
    let Pending { hours, last_used } = counts.take();
    if hours.is_empty() {
        return Ok(());
    }
    // A reader deleted since its request has no row left to count against...
    let existing = existing(last_used.keys()).await?;
    let (connections, keys): (Vec<_>, Vec<_>) = hours
        .into_iter()
        .filter(|((reader, _), _)| existing.contains(reader))
        .partition(|((reader, _), _)| matches!(reader, ReaderId::SdkConnection(_)));
    upsert(connections, "sdk_connection_id").await?;
    upsert(keys, "api_key_id").await?;

    for (reader, at) in last_used.into_iter().filter(|(reader, _)| existing.contains(reader)) {
        let (table, id) = match reader {
            ReaderId::SdkConnection(id) => ("sdk_connections", id),
            ReaderId::ApiKey(id) => ("api_keys", id),
        };
        // Another process may have flushed a newer request already.
        db::table(table)
            .filter(col("id").eq(id) & (col("last_used_at").is_null() | col("last_used_at").lt(at)))
            .update(values! { last_used_at: at })
            .await?;
    }

    Ok(())
}

async fn existing(readers: impl Iterator<Item = &ReaderId>) -> laravel::Result<BTreeSet<ReaderId>> {
    let (connection_ids, key_ids): (Vec<_>, Vec<_>) =
        readers.partition(|reader| matches!(reader, ReaderId::SdkConnection(_)));
    let id = |reader: &ReaderId| match *reader {
        ReaderId::SdkConnection(id) | ReaderId::ApiKey(id) => id,
    };
    let connection_ids: Vec<u64> = connection_ids.into_iter().map(id).collect();
    let key_ids: Vec<u64> = key_ids.into_iter().map(id).collect();
    let (connections, keys) = task::try_join!(
        SdkConnection::query()
            .filter(SdkConnection::id.is_in(&connection_ids))
            .pluck(SdkConnection::id),
        ApiKey::query().filter(ApiKey::id.is_in(&key_ids)).pluck(ApiKey::id),
    )?;

    Ok(connections
        .into_iter()
        .map(ReaderId::SdkConnection)
        .chain(keys.into_iter().map(ReaderId::ApiKey))
        .collect())
}

/// `column` is the reader's column, which with `hour` names the row to add to.
async fn upsert(hours: Vec<((ReaderId, Timestamp), Counts)>, column: &str) -> laravel::Result<()> {
    if hours.is_empty() {
        return Ok(());
    }
    let rows: Vec<_> = hours
        .into_iter()
        .map(|((reader, hour), counts)| {
            let (connection, key) = match reader {
                ReaderId::SdkConnection(id) => (Some(id), None),
                ReaderId::ApiKey(id) => (None, Some(id)),
            };
            values! {
                sdk_connection_id: connection,
                api_key_id: key,
                hour: hour,
                requests: counts.requests,
                unchanged: counts.unchanged,
            }
        })
        .collect();

    db::table("reader_usage")
        .upsert(
            rows,
            [column, "hour"],
            values! {
                requests: col("reader_usage.requests") + db::excluded("requests"),
                unchanged: col("reader_usage.unchanged") + db::excluded("unchanged"),
            },
        )
        .await?;

    Ok(())
}

/// Deletes the hours over 30 days old, daily from the schedule.
pub async fn prune() -> laravel::Result<()> {
    let cutoff = laravel::now().minus(30.days()).timestamp();
    db::table("reader_usage")
        .filter(col("hour").lt(cutoff))
        .delete()
        .await?;

    Ok(())
}
