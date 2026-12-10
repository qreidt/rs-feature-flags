use laravel::model::row;
use laravel::prelude::*;

use crate::listeners::sdk_payloads;
use crate::models::{Environment, Flag, FlagEnvironment, FlagPolicy};

pub mod rules;

#[laravel::input]
#[validate(authorize(FlagPolicy::update_environment, route("flag"), route("environment")))]
pub struct ToggleEnvironment {
    #[validate(required)]
    pub enabled: bool,
}

pub async fn update(
    flag: Flag,
    environment: Environment,
    Valid(input): Valid<ToggleEnvironment>,
) -> laravel::Result<Redirect> {
    // One statement on the unique pair, so quick repeated flips can't write two rows.
    FlagEnvironment::upsert(
        [row!(FlagEnvironment {
            flag: &flag,
            flag_revision_id: flag.live_revision_id()?,
            environment: &environment,
            enabled: input.enabled,
        })],
        [FlagEnvironment::flag_revision_id, FlagEnvironment::environment_id],
        [FlagEnvironment::enabled],
    )
    .await?;
    // `upsert` fires no model events, so the SDK payload listeners never see it.
    sdk_payloads::bump().await?;

    Ok(redirect!(super::show, &flag))
}
