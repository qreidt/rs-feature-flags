use std::collections::BTreeSet;

use laravel::prelude::*;
use laravel::task;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::{
    Environment, Flag, FlagEnvironment, FlagRevision, Project, RevisionStatus, TargetingRule, ValueType,
};

/// What a flag serves in one environment, by its live revision.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum State {
    Off,
    /// `percent` comes from the first rule by position that serves only part of the users it
    /// matches, and `count` says how many rules do.
    Rollout {
        percent: i32,
        count: usize,
    },
    Rules {
        count: usize,
    },
    /// On with no rules, so everyone gets the flag's default value.
    Default,
}

impl State {
    /// From a live row with its rules in position order. No row means off.
    pub fn of(row: Option<&FlagEnvironment>) -> Self {
        let Some(row) = row.filter(|row| row.enabled) else {
            return Self::Off;
        };
        let rollouts: Vec<i32> = row
            .targeting_rules
            .iter()
            .filter_map(|rule| rule.rollout_percentage)
            .filter(|&percent| percent < 100)
            .collect();

        match (rollouts.first(), row.targeting_rules.len()) {
            (Some(&percent), _) => Self::Rollout {
                percent,
                count: rollouts.len(),
            },
            (None, 0) => Self::Default,
            (None, count) => Self::Rules { count },
        }
    }

    /// What Elsewhere compares. Rules don't count, since environments often differ in them on
    /// purpose, like a beta group in staging only.
    pub fn reach(self) -> Reach {
        match self {
            Self::Off => Reach::Off,
            Self::Rollout { percent, .. } => Reach::Percent { percent },
            Self::Rules { .. } | Self::Default => Reach::On,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Reach {
    Off,
    On,
    Percent { percent: i32 },
}

/// The other environments that read one way, where the shown one reads another.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Elsewhere {
    pub reach: Reach,
    pub environments: Vec<String>,
}

/// One flag as the dashboard lists it, in the environment shown.
#[derive(Serialize)]
pub struct FlagRow {
    pub key: String,
    pub value_type: ValueType,
    pub project: Option<Project>,
    pub draft_open: bool,
    pub state: State,
    /// Empty when the flag reads the same everywhere.
    pub elsewhere: Vec<Elsewhere>,
    pub updated_at: Timestamp,
}

impl FlagRow {
    pub fn differs(&self) -> bool {
        !self.elsewhere.is_empty()
    }
}

/// One environment's card.
#[derive(Serialize)]
pub struct EnvironmentSummary {
    pub key: String,
    pub description: Option<String>,
    pub protected: bool,
    /// The flags not off here.
    pub flags_on: usize,
    /// The flags in a partial rollout here.
    pub partial: usize,
}

/// Every flag's live state in every environment, newest update first, as `/flags` lists them.
pub struct FlagStates {
    pub environments: Vec<Environment>,
    flags: Vec<(Flag, Vec<State>)>,
    drafted: BTreeSet<u64>,
}

impl FlagStates {
    /// Five queries however many flags there are: the environments, the flags, their live
    /// revisions, those revisions' rows with their rules, and the flags with a draft.
    pub async fn load() -> laravel::Result<Self> {
        let (environments, flags, drafted) = task::try_join!(
            Environment::query().order_by(Environment::id.asc()).get(),
            Flag::query()
                .with(Flag::project)
                .with(Flag::published_revision.with(FlagRevision::flag_environments.with(
                    FlagEnvironment::targeting_rules.query(|rules| {
                        rules
                            .order_by(TargetingRule::position.asc())
                            .order_by(TargetingRule::id.asc())
                    }),
                )),)
                .order_by(Flag::updated_at.desc())
                .order_by(Flag::id.desc())
                .get(),
            FlagRevision::query()
                .filter(FlagRevision::status.eq(RevisionStatus::Draft))
                .pluck(FlagRevision::flag_id),
        )?;
        let flags = flags
            .into_iter()
            .map(|flag| {
                let states = environments
                    .iter()
                    .map(|environment| state_in(&flag, environment))
                    .collect();
                (flag, states)
            })
            .collect();

        Ok(Self {
            environments,
            flags,
            drafted: drafted.into_iter().collect(),
        })
    }

    pub fn total(&self) -> usize {
        self.flags.len()
    }

    /// The environment to show: the one named, else the first protected one, else the first.
    pub fn pick(&self, key: Option<&str>) -> Option<usize> {
        let environments = &self.environments;

        key.and_then(|key| environments.iter().position(|environment| environment.key == key))
            .or_else(|| environments.iter().position(|environment| environment.protected))
            .or_else(|| (!environments.is_empty()).then_some(0))
    }

    pub fn summaries(&self) -> Vec<EnvironmentSummary> {
        self.environments
            .iter()
            .enumerate()
            .map(|(index, environment)| {
                let states = || self.flags.iter().map(|(_, states)| states[index]);

                EnvironmentSummary {
                    key: environment.key.clone(),
                    description: environment.description.clone(),
                    protected: environment.protected,
                    flags_on: states().filter(|&state| state != State::Off).count(),
                    partial: states().filter(|state| matches!(state, State::Rollout { .. })).count(),
                }
            })
            .collect()
    }

    /// Every flag's row in the environment at `shown`.
    pub fn rows(self, shown: usize) -> Vec<FlagRow> {
        let Self {
            environments,
            flags,
            drafted,
        } = self;

        flags
            .into_iter()
            .map(|(flag, states)| FlagRow {
                draft_open: drafted.contains(&flag.id),
                state: states[shown],
                elsewhere: elsewhere(&environments, &states, shown),
                project: flag.project.as_ref().cloned(),
                key: flag.key,
                value_type: flag.value_type,
                updated_at: flag.updated_at,
            })
            .collect()
    }
}

fn state_in(flag: &Flag, environment: &Environment) -> State {
    State::of(flag.live_rows().iter().find(|row| row.environment_id == environment.id))
}

/// Groups the other environments by how they read, in environment order, leaving out the ones
/// that read as the shown one does.
fn elsewhere(environments: &[Environment], states: &[State], shown: usize) -> Vec<Elsewhere> {
    let here = states[shown].reach();
    let mut groups: Vec<Elsewhere> = Vec::new();

    for (environment, state) in environments.iter().zip(states) {
        let reach = state.reach();
        if reach == here {
            continue;
        }
        match groups.iter_mut().find(|group| group.reach == reach) {
            Some(group) => group.environments.push(environment.key.clone()),
            None => groups.push(Elsewhere {
                reach,
                environments: vec![environment.key.clone()],
            }),
        }
    }

    groups
}
