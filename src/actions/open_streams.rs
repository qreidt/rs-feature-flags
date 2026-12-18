use laravel::db::{self, col, values};
use laravel::prelude::*;

use crate::listeners::sdk_payloads::PayloadWatch;
use crate::models::Environment;

/// The `record-open-streams` tick. It writes this process's open streams per connection, and
/// deletes its rows for connections with none left.
pub async fn record(payloads: Inject<PayloadWatch>) -> laravel::Result<()> {
    let open = payloads.open_counts();
    let process = payloads.process();
    let now = laravel::now().timestamp();

    if !open.is_empty() {
        let rows: Vec<_> = open
            .iter()
            .map(|(&connection, &streams)| {
                values! {
                    process: process,
                    sdk_connection_id: connection,
                    streams: i32::try_from(streams).unwrap_or(i32::MAX),
                    updated_at: now,
                }
            })
            .collect();
        db::table("open_streams")
            .upsert(rows, ["process", "sdk_connection_id"], ["streams", "updated_at"])
            .await?;
    }
    let connections: Vec<u64> = open.into_keys().collect();
    db::table("open_streams")
        .filter(col("process").eq(process) & col("sdk_connection_id").is_not_in(&connections))
        .delete()
        .await?;

    Ok(())
}

/// The streams open on the environment's connections, across every process. A process that
/// stopped without its last tick leaves a row behind, so rows older than 30 seconds, three
/// missed ticks, don't count.
pub async fn count_in(environment: &Environment) -> laravel::Result<i64> {
    let fresh = laravel::now().minus(30.seconds()).timestamp();
    let connections = db::table("sdk_connections")
        .select(["id"])
        .filter(col("environment_id").eq(environment.id));
    let open: Option<i64> = db::table("open_streams")
        .filter(col("sdk_connection_id").is_in(connections) & col("updated_at").ge(fresh))
        .sum("streams")
        .await?;

    Ok(open.unwrap_or(0))
}

/// Deletes the rows no process has written for a day, daily from the schedule.
pub async fn prune() -> laravel::Result<()> {
    let cutoff = laravel::now().minus(1.days()).timestamp();
    db::table("open_streams")
        .filter(col("updated_at").lt(cutoff))
        .delete()
        .await?;

    Ok(())
}
