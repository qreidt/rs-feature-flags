use std::collections::{BTreeMap, BTreeSet, HashSet};

use laravel::db;
use laravel::model::{create, update};
use serde::Serialize;
use serde_json::{Value, json};

use crate::actions::audit;
use crate::evaluation::Rollout;
use crate::models::{Condition, Environment, Flag, FlagEnvironment, FlagRevision, RevisionStatus, TargetingRule, User};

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

/// The flag's open draft, if it has one.
pub async fn open_draft(flag: &Flag) -> laravel::Result<Option<FlagRevision>> {
    flag.revisions()
        .filter(FlagRevision::status.eq(RevisionStatus::Draft))
        .first()
        .await
}

/// The revision the flag page edits: the open draft, or the live revision when there's none.
pub async fn current(flag: &Flag) -> laravel::Result<FlagRevision> {
    match open_draft(flag).await? {
        Some(draft) => Ok(draft),
        None => FlagRevision::find_or_fail(flag.live_revision_id()?).await,
    }
}

/// The flag's live revision and its open draft, each with its rows.
pub struct Heads {
    pub live: FlagRevision,
    pub draft: Option<FlagRevision>,
}

pub async fn heads(flag: &Flag) -> laravel::Result<Heads> {
    let live = FlagRevision::find_with_rows(flag.live_revision_id()?).await?;
    let draft = match open_draft(flag).await? {
        Some(draft) => Some(FlagRevision::find_with_rows(draft.id).await?),
        None => None,
    };

    Ok(Heads { live, draft })
}

/// The flag's draft, opened by `user` as a copy of the live revision when there's none. Call it
/// inside the write's transaction: it locks the flag's row, so two first changes at once open one
/// draft between them.
pub async fn draft(flag: &Flag, user: &User) -> laravel::Result<FlagRevision> {
    let flag = lock(flag).await?;
    if let Some(draft) = open_draft(&flag).await? {
        return Ok(draft);
    }

    let live = FlagRevision::find_or_fail(flag.live_revision_id()?).await?;
    let draft = open_copy(&flag, &live, user).await?;
    audit::record(user, "revision.opened", &flag, json!({ "number": draft.number })).await?;

    Ok(draft)
}

/// Opens a draft copied from a past revision, by `user`. It isn't published: it's reviewed like any
/// other draft. With a draft already open, that one has to go first: a 409.
pub async fn restore(flag: &Flag, revision: &FlagRevision, user: &User) -> laravel::Result<FlagRevision> {
    db::transaction(async |_| {
        let flag = lock(flag).await?;
        laravel::abort_if(open_draft(&flag).await?.is_some(), 409)?;

        let draft = open_copy(&flag, revision, user).await?;
        let details = json!({ "number": draft.number, "restored": revision.number });
        audit::record(user, "revision.restored", &flag, details).await?;

        Ok(draft)
    })
    .await
}

/// Locks the flag's row until the transaction ends, and reads it again. Whatever changes or settles
/// a draft takes this lock first.
pub async fn lock(flag: &Flag) -> laravel::Result<Flag> {
    Flag::query()
        .filter(Flag::id.eq(flag.id))
        .lock_for_update()
        .first_or_fail()
        .await
}

/// Opens the flag's next draft as a copy of `from`'s default value, rows and rules, each rule keeping
/// its `origin_id`. The caller holds the flag's lock and knows no draft is open.
async fn open_copy(flag: &Flag, from: &FlagRevision, user: &User) -> laravel::Result<FlagRevision> {
    let from = FlagRevision::find_with_rows(from.id).await?;
    let newest = flag.revisions().max(FlagRevision::number).await?.unwrap_or(0);
    let draft = create!(FlagRevision {
        flag,
        number: newest + 1,
        status: RevisionStatus::Draft,
        default_value: from.default_value.clone(),
        creator: user,
    })
    .await?;

    for row in &from.flag_environments {
        let copy = create!(FlagEnvironment {
            flag,
            flag_revision: &draft,
            environment_id: row.environment_id,
            enabled: row.enabled,
        })
        .await?;
        for rule in &row.targeting_rules {
            create!(TargetingRule {
                flag_environment: &copy,
                origin_id: rule.origin_id,
                position: rule.position,
                description: rule.description.clone(),
                conditions: rule.conditions.clone(),
                value: rule.value.clone(),
                rollout_percentage: rule.rollout_percentage,
                hash_attribute: rule.hash_attribute.clone(),
            })
            .await?;
        }
    }

    Ok(draft)
}

/// The URL's rule as it stands in `revision`: the rule there with the same origin, in the same
/// environment. A rule binds by id alone, so it must first be one of this flag's in that
/// environment, in any revision. A rule `revision` doesn't hold, such as one deleted in a draft,
/// is a 404.
pub async fn copy_in(
    revision: &FlagRevision,
    environment: &Environment,
    rule: &TargetingRule,
) -> laravel::Result<TargetingRule> {
    let ours = FlagEnvironment::query()
        .filter(
            FlagEnvironment::id.eq(rule.flag_environment_id)
                & FlagEnvironment::flag_id.eq(revision.flag_id)
                & FlagEnvironment::environment_id.eq(environment.id),
        )
        .exists()
        .await?;
    laravel::abort_unless(ours, 404)?;

    TargetingRule::query()
        .filter(TargetingRule::origin_id.eq(rule.origin_id))
        .has_where(
            TargetingRule::flag_environment,
            FlagEnvironment::flag_revision_id.eq(revision.id) & FlagEnvironment::environment_id.eq(environment.id),
        )
        .first_or_fail()
        .await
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

impl Snapshot {
    /// What revision 1 is compared with: nothing on, and its own default value, so the comparison
    /// lists what it set up.
    pub fn first(revision: &Snapshot) -> Self {
        Self {
            default_value: revision.default_value.clone(),
            environments: BTreeMap::new(),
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
        rule: RuleState,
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

impl Change {
    /// The environment a change is in. A new default value is in none of its own.
    pub fn environment_id(&self) -> Option<u64> {
        match self {
            Self::DefaultValue { .. } => None,
            Self::Switch { environment_id, .. }
            | Self::RuleAdded { environment_id, .. }
            | Self::RuleRemoved { environment_id, .. }
            | Self::RuleEdited { environment_id, .. }
            | Self::Rollout { environment_id, .. }
            | Self::RuleMoved { environment_id, .. } => Some(*environment_id),
        }
    }
}

/// The environments whose served values `changes` reach once `to` is live: each change's own,
/// and for a new default value every environment where `to` is on, since that's where the
/// default is served.
pub fn reached(to: &Snapshot, changes: &[Change]) -> BTreeSet<u64> {
    by_environment(to, changes).into_keys().collect()
}

/// Each environment `changes` reach, as `reached` decides, with the changes reaching it in
/// order.
pub fn by_environment(to: &Snapshot, changes: &[Change]) -> BTreeMap<u64, Vec<Change>> {
    let mut reaching: BTreeMap<u64, Vec<Change>> = BTreeMap::new();
    for change in changes {
        match change.environment_id() {
            Some(id) => reaching.entry(id).or_default().push(change.clone()),
            None => {
                for (id, state) in &to.environments {
                    if state.enabled {
                        reaching.entry(*id).or_default().push(change.clone());
                    }
                }
            }
        }
    }

    reaching
}

/// The revision published just before this one, which it's compared with: none for revision 1.
/// The newest published revision is always the live one, so an open draft's base is live.
pub async fn base_of(flag: &Flag, revision: &FlagRevision) -> laravel::Result<Option<FlagRevision>> {
    flag.revisions()
        .filter(FlagRevision::number.lt(revision.number) & FlagRevision::status.eq(RevisionStatus::Published))
        .order_by(FlagRevision::number.desc())
        .first()
        .await
}

/// A revision against its base: what it changes, and the protected environments that reaches.
/// For the open draft, that's what publishing it would change for apps.
pub struct Review {
    pub base: Option<FlagRevision>,
    pub changes: Vec<Change>,
    /// The protected environments the changes reach, which only an admin may publish to.
    pub protected: Vec<Environment>,
    /// Every environment the changes reach, with the changes reaching it.
    pub reaching: BTreeMap<u64, Vec<Change>>,
}

pub async fn review(flag: &Flag, revision: &FlagRevision) -> laravel::Result<Review> {
    let base = match base_of(flag, revision).await? {
        Some(base) => Some(FlagRevision::find_with_rows(base.id).await?),
        None => None,
    };
    let to = Snapshot::from(&FlagRevision::find_with_rows(revision.id).await?);
    let changes = diff(&base.as_ref().map_or_else(|| Snapshot::first(&to), Snapshot::from), &to);
    let reaching = by_environment(&to, &changes);
    let reached: Vec<u64> = reaching.keys().copied().collect();
    let protected = Environment::query()
        .filter(Environment::id.is_in(&reached) & Environment::protected.eq(true))
        .order_by(Environment::id.asc())
        .get()
        .await?;

    Ok(Review {
        base,
        changes,
        protected,
        reaching,
    })
}

/// Makes the flag's draft live, in one transaction: the revision becomes `published` by `user`
/// with the comment, and the flag points at it with its default value. That one update to the flag
/// is the one payload bump. A revision that stopped being a draft meanwhile is a 404.
pub async fn publish(
    flag: &Flag,
    revision: &FlagRevision,
    user: &User,
    comment: Option<String>,
) -> laravel::Result<()> {
    db::transaction(async |_| {
        let mut flag = lock(flag).await?;
        let mut revision = FlagRevision::find_or_fail(revision.id).await?;
        laravel::abort_if(revision.status != RevisionStatus::Draft, 404)?;

        update!(revision {
            status: RevisionStatus::Published,
            publisher: user,
            published_at: laravel::now().timestamp(),
            comment,
        })
        .await?;
        update!(flag {
            published_revision: &revision,
            default_value: revision.default_value.clone(),
        })
        .await?;

        Ok(())
    })
    .await
}

/// One line for the history: "default value changed · staging: switched on · production: 2 rules
/// changed", environments in id order. Every rule change counts once. `keys` names environments
/// by id; one it doesn't name, since deleted, is left out.
pub fn summarize(changes: &[Change], keys: &BTreeMap<u64, String>) -> String {
    let mut parts = Vec::new();
    if changes
        .iter()
        .any(|change| matches!(change, Change::DefaultValue { .. }))
    {
        parts.push("default value changed".to_owned());
    }

    for (id, key) in keys {
        let mut said = Vec::new();
        let mut rules = 0;
        for change in changes.iter().filter(|change| change.environment_id() == Some(*id)) {
            match change {
                Change::Switch { to: true, .. } => said.push("switched on".to_owned()),
                Change::Switch { to: false, .. } => said.push("switched off".to_owned()),
                _ => rules += 1,
            }
        }
        match rules {
            0 => {}
            1 => said.push("1 rule changed".to_owned()),
            _ => said.push(format!("{rules} rules changed")),
        }
        if !said.is_empty() {
            parts.push(format!("{key}: {}", said.join(", ")));
        }
    }

    if parts.is_empty() {
        "No changes".to_owned()
    } else {
        parts.join(" · ")
    }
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
                rule: rule.clone(),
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
