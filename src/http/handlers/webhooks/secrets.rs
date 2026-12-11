use laravel::db;
use laravel::inertia;
use laravel::model::update;
use laravel::prelude::*;
use serde_json::json;

use crate::actions::audit;
use crate::http::handlers::webhooks;
use crate::models::{User, Webhook, WebhookPolicy};

/// Replaces the signing secret, for when the old one may have leaked.
pub async fn update(Authenticated(user): Authenticated<User>, mut webhook: Webhook) -> laravel::Result<Redirect> {
    user.authorize(WebhookPolicy::update, &webhook).await?;

    db::transaction(async |_| {
        update!(webhook {
            secret: Webhook::new_secret()
        })
        .await?;
        audit::record(&user, "webhook.secret_rotated", &webhook, json!({})).await
    })
    .await?;
    inertia::flash("secret_rotated", true)?;

    Ok(redirect!(webhooks::show, &webhook))
}
