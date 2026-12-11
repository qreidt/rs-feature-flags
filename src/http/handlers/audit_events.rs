use std::collections::{BTreeMap, HashSet};

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::models::{
    ApiKey, Attribute, AuditEvent, Environment, Flag, Invitation, Project, SavedGroup, SdkConnection, User, Webhook,
};

/// `?user=3`, `?subject=environment` and `?flag=checkout-redesign`, in any mix.
#[laravel::query]
#[derive(Serialize)]
pub struct AuditFilter {
    pub user: Option<u64>,
    #[validate(max_length(32))]
    pub subject: Option<String>,
    #[validate(max_length(64))]
    pub flag: Option<String>,
}

/// Every role reads the log: it says who changed what, never a secret.
pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filter): Query<AuditFilter>,
) -> laravel::Result<Page> {
    let events = AuditEvent::query()
        .filter(filter.user.map(|id| AuditEvent::user_id.eq(id)))
        .filter(filter.subject.as_deref().map(|kind| AuditEvent::subject_type.eq(kind)))
        // A flag's key never changes, so its label finds a deleted flag's events too.
        .filter(
            filter
                .flag
                .as_deref()
                .map(|key| AuditEvent::subject_type.eq("flag") & AuditEvent::subject_label.eq(key)),
        )
        .order_by(AuditEvent::id.desc())
        .paginate(50)
        .await?
        .appends(&filter);
    let links = links(events.items(), &user).await?;
    let users = User::query().order_by(User::name.asc()).get().await?;

    Ok(inertia::render(
        "AuditLog/Index",
        props! { events, links, users, filter },
    ))
}

/// Each event's subject page, by event id, for the subjects that still exist and this user can
/// open. One query per subject type on the page.
async fn links(events: &[AuditEvent], user: &User) -> laravel::Result<BTreeMap<u64, String>> {
    let ids = |kind: &str| -> Vec<u64> {
        events
            .iter()
            .filter(|event| event.subject_type == kind)
            .map(|event| event.subject_id)
            .collect()
    };
    // The ids of one type's subjects that still exist.
    macro_rules! existing {
        ($model:ident, $kind:literal) => {
            (
                $kind,
                $model::query()
                    .filter($model::id.is_in(ids($kind)))
                    .get()
                    .await?
                    .into_iter()
                    .map(|model| model.id)
                    .collect::<HashSet<u64>>(),
            )
        };
    }
    let mut existing = BTreeMap::from([
        existing!(Flag, "flag"),
        existing!(Environment, "environment"),
        existing!(Project, "project"),
        existing!(SdkConnection, "sdk_connection"),
        existing!(ApiKey, "api_key"),
        existing!(SavedGroup, "saved_group"),
        existing!(Attribute, "attribute"),
    ]);
    // Only admins open `/users`, where users and invitations are managed, and webhooks.
    if user.is_admin() {
        existing.extend([
            existing!(User, "user"),
            existing!(Invitation, "invitation"),
            existing!(Webhook, "webhook"),
        ]);
    }

    Ok(events
        .iter()
        .filter(|event| {
            existing
                .get(event.subject_type.as_str())
                .is_some_and(|ids| ids.contains(&event.subject_id))
        })
        .map(|event| {
            let label = &event.subject_label;
            let url = match event.subject_type.as_str() {
                "flag" => format!("/flags/{label}"),
                "environment" => "/environments".to_owned(),
                "project" => format!("/flags?project={label}"),
                "sdk_connection" => format!("/sdk-connections/{}", event.subject_id),
                "api_key" => "/api-keys".to_owned(),
                "saved_group" => format!("/saved-groups/{label}/edit"),
                "attribute" => format!("/attributes/{label}/edit"),
                "webhook" => format!("/webhooks/{}", event.subject_id),
                _ => "/users".to_owned(),
            };

            (event.id, url)
        })
        .collect())
}
