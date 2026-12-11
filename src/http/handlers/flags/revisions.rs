use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;

use crate::actions::revisions;
use crate::models::{Environment, Flag, FlagPolicy, FlagRevision, RevisionStatus, User};

pub mod publications;

/// What publishing the revision would change for apps, against the live revision.
/// `blocked_by` names the protected environments that keep this user from publishing it.
pub async fn show(user: Authenticated<User>, flag: Flag, mut revision: FlagRevision) -> laravel::Result<Page> {
    let review = revisions::review(&flag, &revision).await?;
    revision.load(FlagRevision::creator).await?;
    let environments = Environment::query().order_by(Environment::id.asc()).get().await?;

    let blocked_by: Vec<String> = if user.can(FlagPolicy::publish, (&flag, &review.protected[..])).await? {
        Vec::new()
    } else {
        review
            .protected
            .iter()
            .map(|environment| environment.key.clone())
            .collect()
    };
    let live_number = review.live.number;
    let changes = review.changes;

    Ok(inertia::render(
        "Flags/Revisions/Show",
        props! { flag, revision, live_number, changes, environments, blocked_by },
    ))
}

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
