use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::actions::revisions::{self, Change};
use crate::http::handlers::flags;
use crate::models::{Environment, Flag, FlagPolicy, FlagRevision, GroupSummary, User};

/// What publishing the open draft would change for apps.
#[derive(Serialize)]
struct DraftReview {
    /// With its creator.
    draft: FlagRevision,
    changes: Vec<Change>,
    /// The protected environments that keep this user from publishing it.
    blocked_by: Vec<String>,
}

/// The Review and publish tab, with no review while no draft is open.
pub async fn show(user: Authenticated<User>, flag: Flag) -> laravel::Result<Page> {
    let header = flags::header(&flag, &revisions::heads(&flag).await?).await?;
    let review = match revisions::open_draft(&flag).await? {
        Some(draft) => Some(review(&user, &flag, draft).await?),
        None => None,
    };
    let environments = Environment::query().order_by(Environment::id.asc()).get().await?;
    let saved_groups = GroupSummary::all().await?;

    Ok(inertia::render(
        "Flags/Draft",
        props! { flag, header, review, environments, saved_groups },
    ))
}

async fn review(user: &Authenticated<User>, flag: &Flag, mut draft: FlagRevision) -> laravel::Result<DraftReview> {
    let review = revisions::review(flag, &draft).await?;
    draft.load(FlagRevision::creator).await?;
    let blocked_by = if user.can(FlagPolicy::publish, (flag, &review.protected[..])).await? {
        Vec::new()
    } else {
        review
            .protected
            .iter()
            .map(|environment| environment.key.clone())
            .collect()
    };

    Ok(DraftReview {
        draft,
        changes: review.changes,
        blocked_by,
    })
}
