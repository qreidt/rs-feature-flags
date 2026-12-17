use laravel::prelude::*;

use crate::actions::revisions;
use crate::http::handlers::flags;
use crate::models::{Flag, FlagPolicy, FlagRevision, RevisionStatus, User};

/// Opens a draft copied from a past published revision and shows its review. Nothing reaches apps
/// until someone publishes that draft.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    flag: Flag,
    revision: FlagRevision,
) -> laravel::Result<Redirect> {
    user.authorize(FlagPolicy::update, &flag).await?;
    let past = revision.status == RevisionStatus::Published && flag.published_revision_id != Some(revision.id);
    laravel::abort_unless(past, 404)?;

    revisions::restore(&flag, &revision, &user).await?;

    Ok(redirect!(flags::draft::show, &flag))
}
