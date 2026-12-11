use laravel::cache;
use laravel::event::{Event, listener};
use laravel::model::{Created, Deleted, Updated};
use laravel::prelude::*;

use crate::models::{Environment, Flag, FlagEnvironment, SavedGroup, TargetingRule};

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
/// nothing about connections is in the payload. Rows and rules have their own listeners below.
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
    // Created too: a rule may name the key before the group exists.
    saved_group_created: Created<SavedGroup>,
    saved_group_updated: Updated<SavedGroup>,
    saved_group_deleted: Deleted<SavedGroup>,
}

/// Bumps only for a row of its flag's live revision: a draft's rows reach no app until it's
/// published, which moves the flag's pointer and bumps through `flag_updated`.
async fn bump_if_live(row: &FlagEnvironment) -> laravel::Result<()> {
    let live = Flag::query()
        .filter(Flag::id.eq(row.flag_id) & Flag::published_revision_id.eq(row.flag_revision_id))
        .exists()
        .await?;
    if live {
        bump().await?;
    }

    Ok(())
}

async fn bump_if_rule_live(rule: &TargetingRule) -> laravel::Result<()> {
    match FlagEnvironment::find(rule.flag_environment_id).await? {
        Some(row) => bump_if_live(&row).await,
        // Gone with its row, whose own delete decided.
        None => Ok(()),
    }
}

/// Writes a listener per row or rule event, each bumping only for the live revision.
macro_rules! bump_if_live_on {
    ($check:ident, $($name:ident: $event:ty),* $(,)?) => {
        $(
            #[listener]
            pub async fn $name(event: Event<$event>) -> laravel::Result<()> {
                $check(&event.model).await
            }
        )*
    };
}

bump_if_live_on! {
    bump_if_live,
    flag_environment_created: Created<FlagEnvironment>,
    flag_environment_updated: Updated<FlagEnvironment>,
    flag_environment_deleted: Deleted<FlagEnvironment>,
}

bump_if_live_on! {
    bump_if_rule_live,
    targeting_rule_created: Created<TargetingRule>,
    targeting_rule_updated: Updated<TargetingRule>,
    targeting_rule_deleted: Deleted<TargetingRule>,
}
