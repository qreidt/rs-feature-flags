use laravel::db;
use laravel::model::row;
use laravel::prelude::*;

use crate::actions::revisions;
use crate::models::{Environment, Flag, FlagEnvironment, FlagPolicy, User};

pub mod rules;

#[laravel::input]
#[validate(authorize(FlagPolicy::update, route("flag")))]
pub struct ToggleEnvironment {
    #[validate(required)]
    pub enabled: bool,
}

/// Switches the flag in the environment, in its draft.
pub async fn update(
    Authenticated(user): Authenticated<User>,
    flag: Flag,
    environment: Environment,
    Valid(input): Valid<ToggleEnvironment>,
) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        let draft = revisions::draft(&flag, &user).await?;

        // One statement on the unique pair, so quick repeated flips can't write two rows.
        FlagEnvironment::upsert(
            [row!(FlagEnvironment {
                flag: &flag,
                flag_revision_id: draft.id,
                environment: &environment,
                enabled: input.enabled,
            })],
            [FlagEnvironment::flag_revision_id, FlagEnvironment::environment_id],
            [FlagEnvironment::enabled],
        )
        .await?;

        Ok(())
    })
    .await?;

    Ok(redirect!(super::show, &flag))
}
