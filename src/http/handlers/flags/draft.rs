use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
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
    /// The keys of the environments publishing it would change.
    reaches: Vec<String>,
    live: Option<Publication>,
    /// The protected environments that keep this user from publishing it.
    blocked_by: Vec<String>,
}

/// Who published the live revision, and when.
#[derive(Serialize)]
struct Publication {
    /// A name, null once that user is removed or for the backfilled revision 1.
    publisher: Option<String>,
    published_at: Option<Timestamp>,
}

/// The Review and publish tab, with no review while no draft is open.
pub async fn show(user: Authenticated<User>, flag: Flag) -> laravel::Result<Page> {
    let header = flags::header(&flag, &revisions::heads(&flag).await?).await?;
    let environments = Environment::query().order_by(Environment::id.asc()).get().await?;
    let review = match revisions::open_draft(&flag).await? {
        Some(draft) => Some(review(&user, &flag, draft, &environments).await?),
        None => None,
    };
    let saved_groups = GroupSummary::all().await?;

    Ok(inertia::render(
        "Flags/Draft",
        props! { flag, header, review, environments, saved_groups },
    ))
}

async fn review(
    user: &Authenticated<User>,
    flag: &Flag,
    mut draft: FlagRevision,
    environments: &[Environment],
) -> laravel::Result<DraftReview> {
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

    let reaches = environments
        .iter()
        .filter(|environment| review.reaching.contains_key(&environment.id))
        .map(|environment| environment.key.clone())
        .collect();
    let live = match review.base {
        Some(mut base) => {
            base.load(FlagRevision::publisher).await?;
            Some(Publication {
                publisher: base.publisher.as_ref().map(|user| user.name.clone()),
                published_at: base.published_at,
            })
        }
        None => None,
    };

    Ok(DraftReview {
        draft,
        changes: review.changes,
        reaches,
        live,
        blocked_by,
    })
}
