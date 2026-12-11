use std::collections::{BTreeMap, BTreeSet};

use laravel::prelude::*;
use serde_json::Value;

use crate::evaluation::{FlagDefinition, RuleDefinition, SavedGroups};
use crate::models::{Environment, Flag, FlagEnvironment, FlagRevision, SavedGroup, TargetingRule};

/// What `evaluate` needs from a flag in one environment. With no row, or an off one, the flag is
/// off there and its rules stay out, so a payload never shows them. A rule goes out under its
/// origin id, so apps see one id for it however many revisions copy it.
pub fn definition(key: &str, default_value: &Value, row: Option<&FlagEnvironment>) -> FlagDefinition {
    let row = row.filter(|row| row.enabled);
    let rules = row.map(|row| &row.targeting_rules[..]).unwrap_or_default();

    FlagDefinition {
        key: key.to_owned(),
        enabled: row.is_some(),
        default_value: default_value.clone(),
        rules: rules
            .iter()
            .map(|rule| RuleDefinition {
                id: rule.origin_id,
                conditions: rule.conditions.0.clone(),
                rollout: rule.rollout(),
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
        .map(|flag| {
            let definition = definition(&flag.key, &flag.default_value, flag.live_rows().first());

            (flag.key.clone(), definition)
        })
        .collect())
}

/// The groups the definitions' rules name, in one query. An off flag's definition has no rules, so
/// its groups stay out. A key with no group is left out too, and its conditions fail.
pub async fn saved_groups<'a>(
    definitions: impl IntoIterator<Item = &'a FlagDefinition>,
) -> laravel::Result<SavedGroups> {
    let keys: BTreeSet<&str> = definitions
        .into_iter()
        .flat_map(|definition| &definition.rules)
        .flat_map(|rule| &rule.conditions)
        .filter(|condition| condition.operator.names_a_group())
        .filter_map(|condition| condition.values.first().map(String::as_str))
        .collect();
    if keys.is_empty() {
        return Ok(SavedGroups::new());
    }

    let groups = SavedGroup::query().filter(SavedGroup::key.is_in(keys)).get().await?;

    Ok(groups
        .iter()
        .map(|group| (group.key.clone(), group.definition()))
        .collect())
}
