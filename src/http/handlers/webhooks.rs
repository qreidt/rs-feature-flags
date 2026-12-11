use laravel::db::{self, Json};
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::{Field, RuleError, ValidationRule};
use serde_json::{Value, json};

use crate::actions::audit;
use crate::models::{Environment, User, Webhook, WebhookEvent, WebhookPolicy};

#[laravel::input]
#[validate(authorize(WebhookPolicy::create))]
pub struct NewWebhook {
    #[validate(required, max_length(100))]
    pub name: String,
    #[validate(bail, required, max_length(2048), url, LocalOrHttps, label = "URL")]
    pub url: String,
    /// `None` hears every environment.
    #[validate(exists(Environment::id).message("Choose an environment from the list."))]
    pub environment_id: Option<u64>,
    // A browser sends no `events[]` at all when no box is ticked.
    #[serde(default)]
    #[validate(required.message("Choose at least one event."), distinct)]
    pub events: Vec<WebhookEvent>,
    // A browser leaves an unticked switch out of the form.
    #[serde(default)]
    pub enabled: bool,
}

/// `https`, or `http` to this machine for local work.
pub struct LocalOrHttps;

impl ValidationRule for LocalOrHttps {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let url = field
            .value
            .and_then(|value| value.as_str())
            .and_then(|text| url::Url::parse(text).ok());

        match url {
            Some(url) if url.scheme() == "https" => Ok(()),
            Some(url) if url.scheme() == "http" && matches!(url.host_str(), Some("localhost" | "127.0.0.1")) => Ok(()),
            _ => Err(field.reject("The URL must use https, except http://localhost and http://127.0.0.1.")),
        }
    }
}

/// What a webhook is, for the audit log. Never its secret.
fn summary(webhook: &Webhook) -> Value {
    json!({
        "url": webhook.url,
        "environment": webhook.environment.as_ref().map(|environment| &environment.key),
        "events": &*webhook.events,
        "enabled": webhook.enabled,
    })
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(WebhookPolicy::view_any, ()).await?;
    let webhooks = Webhook::query()
        .with(Webhook::environment)
        .order_by(Webhook::name.asc())
        .get()
        .await?;

    Ok(inertia::render("Webhooks/Index", props! { webhooks }))
}

pub async fn create(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(WebhookPolicy::create, ()).await?;
    let environments = Environment::query().order_by(Environment::id.asc()).get().await?;
    let events = WebhookEvent::ALL;

    Ok(inertia::render("Webhooks/Create", props! { environments, events }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewWebhook>,
) -> laravel::Result<Redirect> {
    let webhook = db::transaction(async |_| {
        let mut webhook = create!(Webhook {
            name: input.name,
            url: input.url,
            environment_id: input.environment_id,
            events: Json(input.events),
            secret: Webhook::new_secret(),
            enabled: input.enabled,
        })
        .await?;
        webhook.load(Webhook::environment).await?;
        audit::record(&user, "webhook.created", &webhook, summary(&webhook)).await?;

        Ok(webhook)
    })
    .await?;

    Ok(redirect!(show, &webhook))
}

pub async fn show(user: Authenticated<User>, mut webhook: Webhook) -> laravel::Result<Page> {
    user.authorize(WebhookPolicy::view_any, ()).await?;
    webhook.load(Webhook::environment).await?;
    let secret = webhook.secret.to_string();

    Ok(inertia::render("Webhooks/Show", props! { webhook, secret }))
}
