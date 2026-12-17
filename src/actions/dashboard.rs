use std::collections::{BTreeMap, BTreeSet};

use laravel::prelude::*;
use laravel::task;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::actions::revisions;
use crate::jobs::retry_after;
use crate::models::{
    ApiKey, Environment, Flag, FlagEnvironment, FlagRevision, Project, RevisionStatus, SdkConnection, TargetingRule,
    ValueType, Webhook, WebhookDelivery,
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
    /// A webhook that hears it is failing. Always false for those who can't see webhooks.
    pub failing: bool,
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

    /// Each environment's card. `webhooks` are the ones the user can see.
    pub fn summaries(&self, webhooks: &[WebhookRow]) -> Vec<EnvironmentSummary> {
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
                    failing: webhooks
                        .iter()
                        .any(|webhook| webhook.hears(environment) && webhook.status.is_failing()),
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

/// How many publishes Last publish looks back through.
const RECENT_PUBLISHES: u64 = 20;

/// What the dashboard shows about the environment picked, beyond its flags.
pub struct EnvironmentDetails {
    pub tiles: Tiles,
    pub readers: Vec<Reader>,
}

impl EnvironmentDetails {
    pub async fn load(environment: &Environment) -> laravel::Result<Self> {
        let (drafts, last_publish, readers) = task::try_join!(
            open_drafts(environment),
            last_publish(environment),
            readers(environment),
        )?;
        let tiles = Tiles {
            drafts,
            last_publish,
            readers: ReaderCounts::of(&readers),
        };

        Ok(Self { tiles, readers })
    }
}

/// The numbers above the flags. Flags on comes from the environment's card.
#[derive(Serialize)]
pub struct Tiles {
    pub drafts: OpenDrafts,
    /// `None` when none of the last 20 publishes reached the environment.
    pub last_publish: Option<Publish>,
    pub readers: ReaderCounts,
}

/// An app or backend that reads the environment's flags.
#[derive(Serialize)]
pub struct Reader {
    pub kind: ReaderKind,
    pub id: u64,
    pub name: String,
    /// An API key's prefix, which tells keys apart without showing the secret.
    pub prefix: Option<String>,
    /// The project it's limited to, if any.
    pub project: Option<Project>,
    pub created_at: Timestamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ReaderKind {
    SdkConnection,
    ApiKey,
}

/// The open drafts that would change the environment if published, newest first.
#[derive(Serialize)]
pub struct OpenDrafts {
    pub count: usize,
    /// The newest two, for the tile's caption.
    pub first: Vec<OpenDraft>,
}

#[derive(Serialize)]
pub struct OpenDraft {
    pub flag: String,
    /// `None` once the user who opened it is removed.
    pub by: Option<String>,
    pub opened_at: Timestamp,
}

#[derive(Serialize)]
pub struct Publish {
    pub flag: String,
    /// `None` once the user who published it is removed.
    pub by: Option<String>,
    pub at: Option<Timestamp>,
}

#[derive(Serialize)]
pub struct ReaderCounts {
    pub connections: usize,
    pub keys: usize,
}

impl ReaderCounts {
    fn of(readers: &[Reader]) -> Self {
        let count = |kind| readers.iter().filter(|reader| reader.kind == kind).count();

        Self {
            connections: count(ReaderKind::SdkConnection),
            keys: count(ReaderKind::ApiKey),
        }
    }
}

async fn open_drafts(environment: &Environment) -> laravel::Result<OpenDrafts> {
    let drafts = FlagRevision::query()
        .filter(FlagRevision::status.eq(RevisionStatus::Draft))
        .with((FlagRevision::flag, FlagRevision::creator))
        .order_by(FlagRevision::created_at.desc())
        .order_by(FlagRevision::id.desc())
        .get()
        .await?;

    let mut reaching = Vec::new();
    for draft in drafts {
        if reaches(&draft, environment).await? {
            reaching.push(OpenDraft {
                flag: draft.flag.key.clone(),
                by: draft.creator.as_ref().map(|user| user.name.clone()),
                opened_at: draft.created_at,
            });
        }
    }

    Ok(OpenDrafts {
        count: reaching.len(),
        first: reaching.into_iter().take(2).collect(),
    })
}

/// The newest publish that changed the environment. Each publish is compared with the one before
/// it, so a publish that changed only other environments is passed over.
async fn last_publish(environment: &Environment) -> laravel::Result<Option<Publish>> {
    let published = FlagRevision::query()
        .filter(FlagRevision::status.eq(RevisionStatus::Published) & FlagRevision::published_at.is_not_null())
        .with((FlagRevision::flag, FlagRevision::publisher))
        .order_by(FlagRevision::published_at.desc())
        .order_by(FlagRevision::id.desc())
        .limit(RECENT_PUBLISHES)
        .get()
        .await?;

    for revision in published {
        if reaches(&revision, environment).await? {
            return Ok(Some(Publish {
                flag: revision.flag.key.clone(),
                by: revision.publisher.as_ref().map(|user| user.name.clone()),
                at: revision.published_at,
            }));
        }
    }

    Ok(None)
}

async fn reaches(revision: &FlagRevision, environment: &Environment) -> laravel::Result<bool> {
    let review = revisions::review(&revision.flag, revision).await?;

    Ok(review.reaching.contains_key(&environment.id))
}

/// The environment's SDK connections, then its API keys, each by name.
async fn readers(environment: &Environment) -> laravel::Result<Vec<Reader>> {
    let (connections, keys) = task::try_join!(
        SdkConnection::query()
            .filter(SdkConnection::environment_id.eq(environment.id))
            .with(SdkConnection::project)
            .order_by(SdkConnection::name.asc())
            .order_by(SdkConnection::id.asc())
            .get(),
        ApiKey::query()
            .filter(ApiKey::environment_id.eq(environment.id))
            .with(ApiKey::project)
            .order_by(ApiKey::name.asc())
            .order_by(ApiKey::id.asc())
            .get(),
    )?;
    let connections = connections.into_iter().map(|connection| Reader {
        kind: ReaderKind::SdkConnection,
        id: connection.id,
        prefix: None,
        project: connection.project.as_ref().cloned(),
        name: connection.name,
        created_at: connection.created_at,
    });
    let keys = keys.into_iter().map(|key| Reader {
        kind: ReaderKind::ApiKey,
        id: key.id,
        prefix: Some(key.prefix),
        project: key.project.as_ref().cloned(),
        name: key.name,
        created_at: key.created_at,
    });

    Ok(connections.chain(keys).collect())
}

/// A webhook as the dashboard shows it to admins.
#[derive(Serialize)]
pub struct WebhookRow {
    pub id: u64,
    pub name: String,
    /// `None` hears every environment.
    pub environment_id: Option<u64>,
    pub status: WebhookStatus,
    /// The events sent in the last 24 hours.
    pub sent: usize,
    /// Of those, the events whose latest attempt succeeded.
    pub delivered: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum WebhookStatus {
    Healthy,
    Failing { next_retry_at: Timestamp },
    GaveUp { attempts: i32 },
    Disabled,
    NoDeliveries,
}

impl WebhookStatus {
    fn of(webhook: &Webhook, latest: Option<&WebhookDelivery>) -> Self {
        if !webhook.enabled {
            return Self::Disabled;
        }
        let Some(latest) = latest else {
            return Self::NoDeliveries;
        };
        if latest.succeeded() {
            return Self::Healthy;
        }

        match retry_after(u32::try_from(latest.attempt).unwrap_or(u32::MAX)) {
            Some(wait) => Self::Failing {
                next_retry_at: latest.created_at + wait,
            },
            None => Self::GaveUp {
                attempts: latest.attempt,
            },
        }
    }

    pub fn is_failing(self) -> bool {
        matches!(self, Self::Failing { .. } | Self::GaveUp { .. })
    }
}

impl WebhookRow {
    /// Every webhook by name, with the status of its latest delivery and its last 24 hours.
    pub async fn load() -> laravel::Result<Vec<Self>> {
        let since = laravel::now().minus(24.hours()).timestamp();
        let (webhooks, recent) = task::try_join!(
            Webhook::query()
                .order_by(Webhook::name.asc())
                .order_by(Webhook::id.asc())
                .get(),
            WebhookDelivery::query()
                .filter(WebhookDelivery::created_at.ge(since))
                .order_by(WebhookDelivery::created_at.asc())
                .order_by(WebhookDelivery::id.asc())
                .get(),
        )?;
        // Oldest first, so each event ends up with its latest attempt.
        let mut events = BTreeMap::new();
        for delivery in &recent {
            events.insert((delivery.webhook_id, delivery.event_id.as_str()), delivery.succeeded());
        }

        let mut rows = Vec::with_capacity(webhooks.len());
        for webhook in webhooks {
            let latest = webhook
                .deliveries()
                .order_by(WebhookDelivery::created_at.desc())
                .order_by(WebhookDelivery::id.desc())
                .first()
                .await?;
            let (sent, delivered) = events
                .range((webhook.id, "")..)
                .take_while(|((id, _), _)| *id == webhook.id)
                .fold((0, 0), |(sent, delivered), (_, &succeeded)| {
                    (sent + 1, delivered + usize::from(succeeded))
                });

            rows.push(Self {
                status: WebhookStatus::of(&webhook, latest.as_ref()),
                sent,
                delivered,
                id: webhook.id,
                name: webhook.name,
                environment_id: webhook.environment_id,
            });
        }

        Ok(rows)
    }

    pub fn hears(&self, environment: &Environment) -> bool {
        self.environment_id.is_none_or(|id| id == environment.id)
    }
}
