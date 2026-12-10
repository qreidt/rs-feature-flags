use laravel::model::update;
use laravel::prelude::*;

use crate::models::{Flag, FlagPolicy, FlagRevision, RevisionStatus, User};

pub mod publications;

/// Discards the flag's draft. It stays in the history, apps keep the live revision, and the next
/// change opens a new draft.
pub async fn destroy(user: Authenticated<User>, flag: Flag, revision: FlagRevision) -> laravel::Result<Redirect> {
    user.authorize(FlagPolicy::update, &flag).await?;

    // Only while it's still a draft, so one published or discarded meanwhile is as missing as any
    // other revision.
    let discarded = update!(FlagRevision::query()
        .filter(FlagRevision::id.eq(revision.id) & FlagRevision::status.eq(RevisionStatus::Draft))
    {
        status: RevisionStatus::Discarded,
    })
    .await?;
    laravel::abort_if(discarded == 0, 404)?;

    Ok(redirect!(super::show, &flag))
}
