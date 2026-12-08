use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::http::handlers::flags;
use crate::models::{Environment, Flag, FlagPolicy, TargetingRule};

const NOT_A_PERCENTAGE: &str = "Enter a whole number from 0 to 100.";

#[laravel::input]
#[validate(authorize(FlagPolicy::update_environment, route("flag"), route("environment")))]
pub struct NewRollout {
    // Text, as on the rule form, so `2.5` gets this message rather than a decoding error.
    #[validate(
        bail,
        required.message("Enter a whole number from 0 to 100."),
        regex(r"\A(?:100|[1-9]?[0-9])\z").message("Enter a whole number from 0 to 100."),
    )]
    pub rollout_percentage: Option<String>,
}

/// Changes only the percentage, so the release loop of 5%, 25% and 100% never opens the rule
/// form. A rule without a rollout has no percentage to change.
pub async fn update(
    flag: Flag,
    environment: Environment,
    mut rule: TargetingRule,
    Valid(input): Valid<NewRollout>,
) -> laravel::Result<Redirect> {
    super::ensure_rule_of(&flag, &environment, &rule).await?;
    laravel::abort_if(rule.rollout_percentage.is_none(), 404)?;

    // Saving `None` would turn the rollout off, so a parse that fails stops here instead.
    let Some(percentage) = input
        .rollout_percentage
        .as_deref()
        .and_then(|text| text.parse::<i32>().ok())
    else {
        invalid!(rollout_percentage => NOT_A_PERCENTAGE);
    };

    update!(rule {
        rollout_percentage: Some(percentage)
    })
    .await?;

    Ok(redirect!(flags::show, &flag))
}
