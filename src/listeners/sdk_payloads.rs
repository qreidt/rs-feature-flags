use laravel::cache;
use laravel::prelude::*;

/// One counter for every environment: writes are rare next to reads, so rebuilding them all
/// beats working out which environment a write touched.
pub const VERSION: &str = "sdk:payload:version";

/// The current payload version, `0` before the first write.
pub async fn version() -> laravel::Result<i64> {
    Ok(cache::get(VERSION).await?.unwrap_or(0))
}

/// Every environment's payload is rebuilt on its next request. Payloads under the old version
/// expire on their own, so a request that read the old rows can't put them back.
pub async fn bump() -> laravel::Result<()> {
    cache::increment_or_add(VERSION, 1, 30.days()).await?;

    Ok(())
}
