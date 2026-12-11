use std::collections::BTreeMap;

use laravel::prelude::*;

use crate::evaluation::{FlagDefinition, Rollout, RuleDefinition};
use crate::models::{Environment, Flag, FlagEnvironment, FlagRevision, TargetingRule};

/// What `evaluate` needs from a flag in one environment. With no row, or an off one, the flag is
/// off there and its rules stay out, so a payload never shows them. A rule goes out under its
/// origin id, so apps see one id for it however many revisions copy it.
pub fn definition(flag: &Flag, row: Option<&FlagEnvironment>) -> FlagDefinition {
    let row = row.filter(|row| row.enabled);
    let rules = row.map(|row| &row.targeting_rules[..]).unwrap_or_default();

    FlagDefinition {
        key: flag.key.clone(),
        enabled: row.is_some(),
        default_value: flag.default_value.clone(),
        rules: rules
            .iter()
            .map(|rule| RuleDefinition {
                id: rule.origin_id,
                conditions: rule.conditions.0.clone(),
                rollout: rule.rollout_percentage.map(|percentage| Rollout {
                    // A negative percentage can't be saved, but if one were, it pauses the rule
                    // rather than serving everyone.
                    percentage: u32::try_from(percentage).unwrap_or(0),
                    hash_attribute: rule.hash_attribute.clone(),
                }),
                value: rule.value.clone(),
            })
            .collect(),
    }
}

/// Every flag in one environment, or only one project's, keyed and sorted by key, as published. Four
/// queries however many flags there are: the flags, their live revisions, those revisions' rows in
/// this environment, and those rows' rules.
pub async fn for_environment(
    environment: &Environment,
    project_id: Option<u64>,
) -> laravel::Result<BTreeMap<String, FlagDefinition>> {
    let flags = Flag::query()
        // A scoped app never sees a flag in no project.
        .filter(project_id.map(|id| Flag::project_id.eq(id)))
        .with(
            Flag::published_revision.with(
                FlagRevision::flag_environments
                    .query(|rows| rows.filter(FlagEnvironment::environment_id.eq(environment.id)))
                    .with(FlagEnvironment::targeting_rules.query(|rules| {
                        rules
                            .order_by(TargetingRule::position.asc())
                            .order_by(TargetingRule::id.asc())
                    })),
            ),
        )
        .get()
        .await?;

    Ok(flags
        .iter()
        .map(|flag| (flag.key.clone(), definition(flag, flag.live_rows().first())))
        .collect())
}
