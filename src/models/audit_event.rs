use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;
use serde_json::Value;

use crate::models::User;

/// One change someone made in the admin. Written by `audit::record` and never changed after.
#[model]
pub struct AuditEvent {
    pub id: u64,
    /// `None` once the user is removed. `user_name` keeps their name.
    pub user_id: Option<u64>,
    pub user_name: String,
    /// Such as `flag.created` or `revision.published`.
    pub action: String,
    /// Such as `flag` or `sdk_connection`.
    pub subject_type: String,
    pub subject_id: u64,
    /// The subject's key or name at the time, which still reads once it's deleted.
    pub subject_label: String,
    /// What changed. Never a secret, a token or a password hash.
    pub details: Value,
    pub created_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<Option<User>>,
}
