use laravel::model::{create, update};

use crate::models::{Flag, FlagRevision, RevisionStatus};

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
