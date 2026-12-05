use laravel::model::row;
use laravel::prelude::*;

use crate::models::{Environment, Flag, FlagEnvironment};

pub mod rules;

#[laravel::input]
#[validate(authenticated)]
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
            environment: &environment,
            enabled: input.enabled,
        })],
        [FlagEnvironment::flag_id, FlagEnvironment::environment_id],
        [FlagEnvironment::enabled],
    )
    .await?;

    Ok(redirect!(super::show, &flag))
}
