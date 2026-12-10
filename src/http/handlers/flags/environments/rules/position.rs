use laravel::db;
use laravel::model::update;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::actions::revisions;
use crate::http::handlers::flags;
use crate::models::{Environment, Flag, FlagPolicy, TargetingRule, User};

#[laravel::input]
#[validate(authorize(FlagPolicy::update, route("flag")))]
pub struct MoveRule {
    #[validate(required)]
    pub direction: Direction,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    Up,
    Down,
}

/// Swaps the rule with its neighbor in the environment's order, in the flag's draft. At either end,
/// nothing changes.
pub async fn update(
    Authenticated(user): Authenticated<User>,
    flag: Flag,
    environment: Environment,
    rule: TargetingRule,
    Valid(input): Valid<MoveRule>,
) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        let draft = revisions::draft(&flag, &user).await?;
        let rule = revisions::copy_in(&draft, &environment, &rule).await?;

        // Locking the whole list makes moves on it wait for each other, so two quick clicks can't
        // both read the old positions and leave two rules at one position.
        let mut rules = TargetingRule::query()
            .filter(TargetingRule::flag_environment_id.eq(rule.flag_environment_id))
            .order_by(TargetingRule::position.asc())
            .order_by(TargetingRule::id.asc())
            .lock_for_update()
            .get()
            .await?;

        let Some(at) = rules.iter().position(|listed| listed.id == rule.id) else {
            return Ok(());
        };
        let neighbor = match input.direction {
            Direction::Up => at.checked_sub(1),
            Direction::Down => (at + 1 < rules.len()).then_some(at + 1),
        };
        let Some(neighbor) = neighbor else {
            return Ok(());
        };

        let (upper, lower) = (at.min(neighbor), at.max(neighbor));
        let mut below = rules.swap_remove(lower);
        let mut above = rules.swap_remove(upper);
        let (top, next) = (above.position, below.position);

        update!(above { position: next }).await?;
        update!(below { position: top }).await?;

        Ok(())
    })
    .await?;

    Ok(redirect!(flags::show, &flag))
}
