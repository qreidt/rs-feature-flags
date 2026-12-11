use laravel::inertia;
use laravel::prelude::*;

use crate::actions;
use crate::http::handlers::webhooks;
use crate::models::{User, Webhook, WebhookPolicy};

/// Send test: queues a `ping`, even to a disabled webhook, and lands on the page, which watches
/// for its delivery.
pub async fn store(Authenticated(user): Authenticated<User>, webhook: Webhook) -> laravel::Result<Redirect> {
    user.authorize(WebhookPolicy::update, &webhook).await?;

    let event_id = actions::webhooks::ping(&webhook).await?;
    inertia::flash("ping", event_id)?;

    Ok(redirect!(webhooks::show, &webhook))
}
