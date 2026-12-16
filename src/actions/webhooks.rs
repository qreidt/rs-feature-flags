//! The events webhooks hear, as the bodies they get, queued for delivery. Called inside a write's
//! transaction, so the jobs wait for the commit and vanish on a rollback.

use std::collections::BTreeMap;

use laravel::str;
use serde_json::{Value, json};

use crate::actions::revisions::{self, Change, Review};
use crate::jobs::DeliverWebhook;
use crate::models::{Flag, FlagRevision, SavedGroup, User, Webhook, WebhookEvent};

/// `flags.published` for each environment the publish reaches, to the webhooks hearing it there
/// or everywhere. `keys` names environments by id.
pub async fn published(
    flag: &Flag,
    revision: &FlagRevision,
    publisher: &User,
    comment: Option<&str>,
    review: &Review,
    keys: &BTreeMap<u64, String>,
) -> laravel::Result<()> {
    let listening = listening(WebhookEvent::FlagsPublished).await?;

    for (environment_id, changes) in &review.reaching {
        let Some(key) = keys.get(environment_id) else {
            continue;
        };
        let webhooks: Vec<&Webhook> = listening
            .iter()
            .filter(|webhook| webhook.environment_id.is_none_or(|id| id == *environment_id))
            .collect();
        if webhooks.is_empty() {
            continue;
        }

        let summary = revisions::summarize(changes, &BTreeMap::from([(*environment_id, key.clone())]));
        let changes = changes.iter().map(change_body).collect::<Result<Vec<_>, _>>()?;
        let fields = json!({
            "environment": { "key": key },
            "flag": { "key": flag.key, "value_type": flag.value_type },
            "revision": {
                "number": revision.number,
                "comment": comment,
                "published_by": publisher.name,
                "summary": summary,
            },
            "changes": changes,
        });
        send(WebhookEvent::FlagsPublished.name(), fields, webhooks).await?;
    }

    Ok(())
}

/// `saved_group.updated` to every webhook hearing it, whatever its environment, since a group
/// reaches them all. `change` is `created`, `updated` or `deleted`. Never the group's IDs.
pub async fn group_changed(group: &SavedGroup, change: &str) -> laravel::Result<()> {
    let listening = listening(WebhookEvent::SavedGroupUpdated).await?;
    let fields = json!({
        "saved_group": {
            "key": group.key,
            "name": group.name,
            "kind": group.kind,
            "change": change,
        },
    });

    send(WebhookEvent::SavedGroupUpdated.name(), fields, &listening).await?;

    Ok(())
}

/// A `ping` to one webhook, for Send test. Returns its event `id`.
pub async fn ping(webhook: &Webhook) -> laravel::Result<String> {
    send("ping", json!({ "webhook": { "name": webhook.name } }), [webhook]).await
}

/// The enabled webhooks hearing `event`, wherever they listen.
async fn listening(event: WebhookEvent) -> laravel::Result<Vec<Webhook>> {
    let webhooks = Webhook::query()
        .filter(Webhook::enabled.eq(true))
        .order_by(Webhook::id.asc())
        .get()
        .await?;

    Ok(webhooks
        .into_iter()
        .filter(|webhook| webhook.events.contains(&event))
        .collect())
}

/// Queues one event for each webhook and returns its `id`. They share it, as Standard Webhooks
/// has one message to many endpoints share it.
async fn send<'a>(
    event: &str,
    fields: Value,
    webhooks: impl IntoIterator<Item = &'a Webhook>,
) -> laravel::Result<String> {
    let id = format!("msg_{}", str::random(24));
    let mut body = json!({
        "id": id,
        "event": event,
        "occurred_at": laravel::now().timestamp().to_string(),
    });
    if let (Some(body), Value::Object(fields)) = (body.as_object_mut(), fields) {
        body.extend(fields);
    }
    let body = body.to_string();

    for webhook in webhooks {
        DeliverWebhook {
            webhook: webhook.clone(),
            event: event.to_owned(),
            event_id: id.clone(),
            body: body.clone(),
        }
        .dispatch()
        .await?;
    }

    Ok(id)
}

/// A change as a body carries it: the event names its environment once, by key, and a rollout
/// sends its percentages without the rule, which only the review shows.
fn change_body(change: &Change) -> serde_json::Result<Value> {
    let mut value = serde_json::to_value(change)?;
    if let Some(fields) = value.as_object_mut() {
        fields.remove("environment_id");
        if matches!(change, Change::Rollout { .. }) {
            fields.remove("rule");
        }
    }

    Ok(value)
}
