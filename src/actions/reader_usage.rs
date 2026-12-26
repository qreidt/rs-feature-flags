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

use crate::models::{ApiKey, Environment, ReaderUsage, SdkConnection};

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
        let hour = hour_of(now)?;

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

    /// Adds counts that couldn't be written to those made since.
    fn put_back(&self, unwritten: Pending) {
        let mut pending = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        for (hour, counts) in unwritten.hours {
            let since = pending.hours.entry(hour).or_default();
            since.requests += counts.requests;
            since.unchanged += counts.unchanged;
        }
        for (reader, at) in unwritten.last_used {
            pending.last_used.entry(reader).or_insert(at);
        }
    }
}

/// The `flush-reader-usage` tick. It adds this process's counts to each hour's row, so servers
/// flushing the same hour add up rather than overwrite each other. When that fails, the next flush
/// writes them.
pub async fn flush(counts: Inject<UsageCounts>) -> laravel::Result<()> {
    let pending = counts.take();
    if pending.hours.is_empty() {
        return Ok(());
    }

    let written = write(&pending).await;
    if written.is_err() {
        counts.put_back(pending);
    }

    written
}

/// Writes all of it or nothing, so that trying again counts no request twice.
async fn write(Pending { hours, last_used }: &Pending) -> laravel::Result<()> {
    // A reader deleted since its request has no row left to count against...
    let existing = existing(last_used.keys()).await?;
    let (connections, keys): (Vec<_>, Vec<_>) = hours
        .iter()
        .filter(|((reader, _), _)| existing.contains(reader))
        .partition(|((reader, _), _)| matches!(reader, ReaderId::SdkConnection(_)));

    db::transaction(async |_| {
        // Before the counts, since deleting a reader locks its row and then its counts...
        for (&reader, &at) in last_used.iter().filter(|(reader, _)| existing.contains(reader)) {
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
        upsert(&connections, "sdk_connection_id").await?;
        upsert(&keys, "api_key_id").await
    })
    .await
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
async fn upsert(hours: &[(&(ReaderId, Timestamp), &Counts)], column: &str) -> laravel::Result<()> {
    if hours.is_empty() {
        return Ok(());
    }
    let rows: Vec<_> = hours
        .iter()
        .map(|&(&(reader, hour), counts)| {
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

/// The start of the hour `at` falls in.
fn hour_of(at: Timestamp) -> laravel::Result<Timestamp> {
    Ok(at.round(TimestampRound::new().smallest(Unit::Hour).mode(RoundMode::Trunc))?)
}

fn reader_of(usage: &ReaderUsage) -> Option<ReaderId> {
    match (usage.sdk_connection_id, usage.api_key_id) {
        (Some(id), _) => Some(ReaderId::SdkConnection(id)),
        (None, Some(id)) => Some(ReaderId::ApiKey(id)),
        (None, None) => None,
    }
}

/// One hour of an environment's requests.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Hour {
    /// The hour's start, in UTC.
    pub hour: Timestamp,
    pub requests: i64,
    pub unchanged: i64,
}

/// Every reader's requests in the last 24 hours: the current hour and the 23 before it.
pub struct Traffic {
    /// Oldest first.
    hours: Vec<Timestamp>,
    usage: Vec<ReaderUsage>,
    /// The environment each reader reads.
    environments: BTreeMap<ReaderId, u64>,
}

impl Traffic {
    pub async fn load() -> laravel::Result<Self> {
        let current = hour_of(laravel::now().timestamp())?;
        let hours: Vec<Timestamp> = (0..24).rev().map(|ago: i64| current - ago.hours()).collect();
        let (usage, connections, keys) = task::try_join!(
            ReaderUsage::query().filter(ReaderUsage::hour.ge(hours[0])).get(),
            SdkConnection::query().get(),
            ApiKey::query().get(),
        )?;
        let environments = connections
            .iter()
            .map(|connection| (ReaderId::SdkConnection(connection.id), connection.environment_id))
            .chain(keys.iter().map(|key| (ReaderId::ApiKey(key.id), key.environment_id)))
            .collect();

        Ok(Self {
            hours,
            usage,
            environments,
        })
    }

    fn usage_in(&self, environment: &Environment) -> impl Iterator<Item = &ReaderUsage> {
        self.usage.iter().filter(move |usage| {
            reader_of(usage).and_then(|reader| self.environments.get(&reader)) == Some(&environment.id)
        })
    }

    pub fn requests_in(&self, environment: &Environment) -> i64 {
        self.usage_in(environment).map(|usage| usage.requests).sum()
    }

    /// The environment's SDK connections and API keys.
    pub fn readers_in(&self, environment: &Environment) -> usize {
        self.environments.values().filter(|&&id| id == environment.id).count()
    }

    /// The 24 hours, oldest first, with 0 for an hour without requests.
    pub fn hourly_in(&self, environment: &Environment) -> Vec<Hour> {
        self.hours
            .iter()
            .map(|&hour| {
                let usage = || self.usage_in(environment).filter(move |usage| usage.hour == hour);

                Hour {
                    hour,
                    requests: usage().map(|usage| usage.requests).sum(),
                    unchanged: usage().map(|usage| usage.unchanged).sum(),
                }
            })
            .collect()
    }

    pub fn requests_of(&self, reader: ReaderId) -> i64 {
        self.usage
            .iter()
            .filter(|usage| reader_of(usage) == Some(reader))
            .map(|usage| usage.requests)
            .sum()
    }
}
