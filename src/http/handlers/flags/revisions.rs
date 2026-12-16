use std::collections::BTreeMap;

use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;
use serde_json::json;

use crate::actions::audit;
use crate::actions::revisions::{self, Snapshot};
use crate::http::handlers::flags;
use crate::models::{
    AuditEvent, Environment, Flag, FlagEnvironment, FlagPolicy, FlagRevision, RevisionStatus, TargetingRule, User,
};

pub mod publications;
pub mod restorations;

/// One row of a flag's history: what's needed to list a revision, without its rows.
#[derive(Serialize)]
struct HistoryRow {
    id: u64,
    number: i32,
    status: RevisionStatus,
    comment: Option<String>,
    /// Names, null once that user is removed or for the backfilled revision 1.
    creator: Option<String>,
    publisher: Option<String>,
    created_at: Timestamp,
    published_at: Option<Timestamp>,
    summary: String,
}

/// The History tab: every revision, newest first, each summarized against the revision published
/// before it, and the flag's last events.
pub async fn index(flag: Flag) -> laravel::Result<Page> {
    let header = flags::header(&flag, &revisions::heads(&flag).await?).await?;
    let revisions = flag
        .revisions()
        .with((
            FlagRevision::creator,
            FlagRevision::publisher,
            FlagRevision::flag_environments
                .query(|rows| rows.order_by(FlagEnvironment::id.asc()))
                .with(FlagEnvironment::targeting_rules.query(|rules| {
                    rules
                        .order_by(TargetingRule::position.asc())
                        .order_by(TargetingRule::id.asc())
                })),
        ))
        .order_by(FlagRevision::number.asc())
        .get()
        .await?;
    let keys: BTreeMap<u64, String> = Environment::query()
        .get()
        .await?
        .into_iter()
        .map(|environment| (environment.id, environment.key))
        .collect();

    // Oldest first, so each revision meets the newest published one before it.
    let mut published: Option<Snapshot> = None;
    let mut rows = Vec::with_capacity(revisions.len());
    for revision in &revisions {
        let snapshot = Snapshot::from(revision);
        let summary = match &published {
            Some(base) => revisions::summarize(&revisions::diff(base, &snapshot), &keys),
            None => "Created".to_owned(),
        };
        rows.push(HistoryRow {
            id: revision.id,
            number: revision.number,
            status: revision.status,
            comment: revision.comment.clone(),
            creator: revision.creator.as_ref().map(|user| user.name.clone()),
            publisher: revision.publisher.as_ref().map(|user| user.name.clone()),
            created_at: revision.created_at,
            published_at: revision.published_at,
            summary,
        });
        if revision.status == RevisionStatus::Published {
            published = Some(snapshot);
        }
    }
    rows.reverse();
    let recent_events = AuditEvent::query()
        .filter(AuditEvent::subject_type.eq("flag") & AuditEvent::subject_id.eq(flag.id))
        .order_by(AuditEvent::id.desc())
        .limit(5)
        .get()
        .await?;

    Ok(inertia::render(
        "Flags/Revisions/Index",
        props! { flag, header, revisions => rows, recent_events },
    ))
}

/// A revision against the one published before it: for the open draft, what publishing it would
/// change for apps. `blocked_by` names the protected environments that keep this user from
/// publishing it.
pub async fn show(user: Authenticated<User>, flag: Flag, mut revision: FlagRevision) -> laravel::Result<Page> {
    let header = flags::header(&flag, &revisions::heads(&flag).await?).await?;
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
    let base = review.base;
    let changes = review.changes;
    // A past published revision may be restored, once no draft is open.
    let restorable = revision.status == RevisionStatus::Published && flag.published_revision_id != Some(revision.id);

    Ok(inertia::render(
        "Flags/Revisions/Show",
        props! { flag, header, revision, base, changes, environments, blocked_by, restorable },
    ))
}

/// Discards the flag's draft. It stays in the history, apps keep the live revision, and the next
/// change opens a new draft.
pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    flag: Flag,
    revision: FlagRevision,
) -> laravel::Result<Redirect> {
    user.authorize(FlagPolicy::update, &flag).await?;

    db::transaction(async |_| {
        // Only while it's still a draft, so one published or discarded meanwhile is as missing as
        // any other revision.
        let discarded = update!(FlagRevision::query()
            .filter(FlagRevision::id.eq(revision.id) & FlagRevision::status.eq(RevisionStatus::Draft))
        {
            status: RevisionStatus::Discarded,
        })
        .await?;
        laravel::abort_if(discarded == 0, 404)?;

        audit::record(&user, "revision.discarded", &flag, json!({ "number": revision.number })).await
    })
    .await?;

    Ok(redirect!(flags::show, &flag))
}
