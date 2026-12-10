use std::collections::{BTreeMap, BTreeSet, HashSet};

use laravel::model::{create, update};
use serde::Serialize;
use serde_json::Value;

use crate::evaluation::Rollout;
use crate::models::{Condition, Flag, FlagRevision, RevisionStatus, TargetingRule};

/// Publishes a new flag's revision 1 with its default value, and points the flag at it.
pub async fn create_first(flag: &Flag) -> laravel::Result<FlagRevision> {
    let revision = create!(FlagRevision {
        flag,
        number: 1,
        status: RevisionStatus::Published,
        default_value: flag.default_value.clone(),
        published_at: laravel::now().timestamp(),
    })
    .await?;

    // The flag was just created: pointing it at its first revision isn't a change to it, so its
    // `updated_at` stays and no event fires.
    update!(Flag::query().filter(Flag::id.eq(flag.id)) {
        published_revision: &revision,
        updated_at: flag.updated_at,
    })
    .await?;

    Ok(revision)
}

/// What a revision serves: its default value, and each environment's switch and rules in order.
/// Plain data, so comparing two revisions needs no database.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Snapshot {
    pub default_value: Value,
    /// By environment id. A missing environment is off with no rules.
    pub environments: BTreeMap<u64, EnvironmentState>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct EnvironmentState {
    pub enabled: bool,
    /// In position order.
    pub rules: Vec<RuleState>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RuleState {
    pub origin_id: u64,
    pub description: Option<String>,
    pub conditions: Vec<Condition>,
    pub value: Value,
    pub rollout: Option<Rollout>,
}

impl From<&TargetingRule> for RuleState {
    fn from(rule: &TargetingRule) -> Self {
        Self {
            origin_id: rule.origin_id,
            description: rule.description.clone(),
            conditions: rule.conditions.0.clone(),
            value: rule.value.clone(),
            rollout: rule.rollout(),
        }
    }
}

/// Reads the revision's loaded rows and their rules, which must be in position order.
impl From<&FlagRevision> for Snapshot {
    fn from(revision: &FlagRevision) -> Self {
        Self {
            default_value: revision.default_value.clone(),
            environments: revision
                .flag_environments
                .iter()
                .map(|row| {
                    let rules = row.targeting_rules.iter().map(RuleState::from).collect();

                    (
                        row.environment_id,
                        EnvironmentState {
                            enabled: row.enabled,
                            rules,
                        },
                    )
                })
                .collect(),
        }
    }
}

/// One difference between two revisions. A rule's `number` is its place from 1, as the flag page
/// lists it: in the newer revision, or in the older one for a removed rule.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Change {
    DefaultValue {
        from: Value,
        to: Value,
    },
    Switch {
        environment_id: u64,
        from: bool,
        to: bool,
    },
    RuleAdded {
        environment_id: u64,
        number: usize,
        rule: RuleState,
    },
    RuleRemoved {
        environment_id: u64,
        number: usize,
        rule: RuleState,
    },
    /// Its description, conditions or served value.
    RuleEdited {
        environment_id: u64,
        number: usize,
        from: RuleState,
        to: RuleState,
    },
    Rollout {
        environment_id: u64,
        number: usize,
        from: Option<Rollout>,
        to: Option<Rollout>,
    },
    RuleMoved {
        environment_id: u64,
        from: usize,
        to: usize,
        rule: RuleState,
    },
}

/// What changes from one revision to the next: the default value, then each environment's switch
/// and rules. Rules match by `origin_id`, so an edit reads as an edit, not a removal and an
/// addition.
pub fn diff(from: &Snapshot, to: &Snapshot) -> Vec<Change> {
    let mut changes = Vec::new();
    if from.default_value != to.default_value {
        changes.push(Change::DefaultValue {
            from: from.default_value.clone(),
            to: to.default_value.clone(),
        });
    }

    let off = EnvironmentState::default();
    let ids: BTreeSet<u64> = from
        .environments
        .keys()
        .chain(to.environments.keys())
        .copied()
        .collect();
    for environment_id in ids {
        let before = from.environments.get(&environment_id).unwrap_or(&off);
        let after = to.environments.get(&environment_id).unwrap_or(&off);

        if before.enabled != after.enabled {
            changes.push(Change::Switch {
                environment_id,
                from: before.enabled,
                to: after.enabled,
            });
        }
        diff_rules(environment_id, &before.rules, &after.rules, &mut changes);
    }

    changes
}

fn diff_rules(environment_id: u64, from: &[RuleState], to: &[RuleState], changes: &mut Vec<Change>) {
    let number_in = |rules: &[RuleState], origin_id| rules.iter().position(|rule| rule.origin_id == origin_id);

    for (at, rule) in from.iter().enumerate() {
        if number_in(to, rule.origin_id).is_none() {
            changes.push(Change::RuleRemoved {
                environment_id,
                number: at + 1,
                rule: rule.clone(),
            });
        }
    }

    let kept = kept_in_order(from, to);
    for (at, rule) in to.iter().enumerate() {
        let number = at + 1;
        let Some(was_at) = number_in(from, rule.origin_id) else {
            changes.push(Change::RuleAdded {
                environment_id,
                number,
                rule: rule.clone(),
            });
            continue;
        };
        let before = &from[was_at];

        if (&before.description, &before.conditions, &before.value)
            != (&rule.description, &rule.conditions, &rule.value)
        {
            changes.push(Change::RuleEdited {
                environment_id,
                number,
                from: before.clone(),
                to: rule.clone(),
            });
        }
        if before.rollout != rule.rollout {
            changes.push(Change::Rollout {
                environment_id,
                number,
                from: before.rollout.clone(),
                to: rule.rollout.clone(),
            });
        }
        if !kept.contains(&rule.origin_id) {
            changes.push(Change::RuleMoved {
                environment_id,
                from: was_at + 1,
                to: number,
                rule: rule.clone(),
            });
        }
    }
}

/// The largest set of rules both revisions hold in the same order. Any other rule they share
/// moved, so swapping two rules is one move, and adding a rule on top moves none.
fn kept_in_order(from: &[RuleState], to: &[RuleState]) -> HashSet<u64> {
    let origins = |rules: &[RuleState]| rules.iter().map(|rule| rule.origin_id).collect::<HashSet<_>>();
    let (in_from, in_to) = (origins(from), origins(to));
    let a: Vec<u64> = from
        .iter()
        .map(|rule| rule.origin_id)
        .filter(|id| in_to.contains(id))
        .collect();
    let b: Vec<u64> = to
        .iter()
        .map(|rule| rule.origin_id)
        .filter(|id| in_from.contains(id))
        .collect();

    // `longest[i][j]` is the longest common subsequence of `a[i..]` and `b[j..]`.
    let mut longest = vec![vec![0usize; b.len() + 1]; a.len() + 1];
    for i in (0..a.len()).rev() {
        for j in (0..b.len()).rev() {
            longest[i][j] = if a[i] == b[j] {
                longest[i + 1][j + 1] + 1
            } else {
                longest[i + 1][j].max(longest[i][j + 1])
            };
        }
    }

    let (mut i, mut j) = (0, 0);
    let mut kept = HashSet::new();
    while i < a.len() && j < b.len() {
        if a[i] == b[j] {
            kept.insert(a[i]);
            (i, j) = (i + 1, j + 1);
        } else if longest[i + 1][j] >= longest[i][j + 1] {
            i += 1;
        } else {
            j += 1;
        }
    }

    kept
}
