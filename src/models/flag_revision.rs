use laravel::model::{BelongsTo, HasMany, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::models::{Flag, FlagEnvironment, User};

/// One numbered version of a flag's default value, switches and rules. It owns its own copies of
/// the rows, so a published revision never changes. `Flag::published_revision` is the live one.
#[model]
pub struct FlagRevision {
    pub id: u64,
    pub flag_id: u64,
    /// From 1, unique per flag.
    pub number: i32,
    pub status: RevisionStatus,
    pub default_value: Value,
    pub comment: Option<String>,
    pub created_by: Option<u64>,
    pub published_by: Option<u64>,
    pub published_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub flag: BelongsTo<Flag>,
    #[has_many]
    pub flag_environments: HasMany<FlagEnvironment>,
    #[belongs_to(foreign_key = "created_by")]
    pub creator: BelongsTo<Option<User>>,
    #[belongs_to(foreign_key = "published_by")]
    pub publisher: BelongsTo<Option<User>>,
}

/// A published revision keeps its status after a later one goes live: only the flag's pointer
/// says which is live.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum RevisionStatus {
    Draft,
    Published,
    Discarded,
}
