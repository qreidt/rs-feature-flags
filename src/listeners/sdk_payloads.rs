use laravel::cache;
use laravel::event::{Event, listener};
use laravel::model::{Created, Deleted, Updated};
use laravel::prelude::*;

use crate::models::{Environment, Flag, FlagEnvironment, TargetingRule};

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

/// Writes a listener per model event that can change a payload. `SdkConnection` isn't here:
/// nothing about connections is in the payload.
macro_rules! bump_on {
    ($($name:ident: $event:ty),* $(,)?) => {
        $(
            #[listener]
            pub async fn $name(_: Event<$event>) -> laravel::Result<()> {
                bump().await
            }
        )*
    };
}

bump_on! {
    flag_created: Created<Flag>,
    flag_updated: Updated<Flag>,
    flag_deleted: Deleted<Flag>,
    environment_created: Created<Environment>,
    environment_updated: Updated<Environment>,
    environment_deleted: Deleted<Environment>,
    flag_environment_created: Created<FlagEnvironment>,
    flag_environment_updated: Updated<FlagEnvironment>,
    flag_environment_deleted: Deleted<FlagEnvironment>,
    targeting_rule_created: Created<TargetingRule>,
    targeting_rule_updated: Updated<TargetingRule>,
    targeting_rule_deleted: Deleted<TargetingRule>,
}
