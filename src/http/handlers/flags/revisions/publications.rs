use std::collections::BTreeMap;

use laravel::db;
use laravel::inertia;
use laravel::prelude::*;

use serde_json::json;

use crate::actions::{audit, revisions, webhooks};
use crate::http::handlers::flags;
use crate::models::{Environment, Flag, FlagPolicy, FlagRevision, RevisionStatus, User};

#[laravel::input]
#[validate(authorize(FlagPolicy::update, route("flag")))]
pub struct PublishRevision {
    #[validate(max_length(1000))]
    pub comment: Option<String>,
}

/// Publishes the flag's draft, which apps get on their next request. A draft with nothing to
/// publish is refused, and so is one reaching a protected environment, unless an admin publishes
/// it.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    flag: Flag,
    revision: FlagRevision,
    Valid(input): Valid<PublishRevision>,
) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        // Every change to a draft takes this lock first, so what's reviewed here is what goes live.
        let flag = revisions::lock(&flag).await?;
        let revision = FlagRevision::find_or_fail(revision.id).await?;
        laravel::abort_if(revision.status != RevisionStatus::Draft, 404)?;

        let review = revisions::review(&flag, &revision).await?;
        laravel::abort_if(review.changes.is_empty(), 422)?;
        user.authorize(FlagPolicy::publish, (&flag, &review.protected[..]))
            .await?;

        let keys: BTreeMap<u64, String> = Environment::query()
            .get()
            .await?
            .into_iter()
            .map(|environment| (environment.id, environment.key))
            .collect();
        let details = json!({
            "number": revision.number,
            "comment": input.comment,
            "summary": revisions::summarize(&review.changes, &keys),
        });

        revisions::publish(&flag, &revision, &user, input.comment.clone()).await?;
        audit::record(&user, "revision.published", &flag, details).await?;
        webhooks::published(&flag, &revision, &user, input.comment.as_deref(), &review, &keys).await
    })
    .await?;
    inertia::flash("published", revision.number)?;

    Ok(redirect!(flags::show, &flag))
}
