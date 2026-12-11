use laravel::db::{self, Json};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{Field, RuleError, ValidationRule};
use serde_json::{Value, json};

use crate::actions::audit;
use crate::models::{Environment, User, Webhook, WebhookDelivery, WebhookEvent, WebhookPolicy};

pub mod pings;
pub mod secrets;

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

#[laravel::input]
#[validate(authorize(WebhookPolicy::update, route("webhook")))]
pub struct EditWebhook {
    #[validate(required, max_length(100))]
    pub name: String,
    #[validate(bail, required, max_length(2048), url, LocalOrHttps, label = "URL")]
    pub url: String,
    #[validate(exists(Environment::id).message("Choose an environment from the list."))]
    pub environment_id: Option<u64>,
    #[serde(default)]
    #[validate(required.message("Choose at least one event."), distinct)]
    pub events: Vec<WebhookEvent>,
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
    let environments = environments().await?;
    let events = WebhookEvent::ALL;

    Ok(inertia::render("Webhooks/Create", props! { environments, events }))
}

async fn environments() -> laravel::Result<Vec<Environment>> {
    Environment::query().order_by(Environment::id.asc()).get().await
}

/// The key of the environment with this ID, for the audit log.
async fn environment_key(id: Option<u64>) -> laravel::Result<Option<String>> {
    Ok(match id {
        Some(id) => Some(Environment::find_or_fail(id).await?.key),
        None => None,
    })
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
    let deliveries = webhook
        .deliveries()
        .order_by(WebhookDelivery::id.desc())
        .limit(20)
        .get()
        .await?;

    Ok(inertia::render("Webhooks/Show", props! { webhook, secret, deliveries }))
}

pub async fn edit(user: Authenticated<User>, mut webhook: Webhook) -> laravel::Result<Page> {
    user.authorize(WebhookPolicy::update, &webhook).await?;
    webhook.load(Webhook::environment).await?;
    let environments = environments().await?;
    let events = WebhookEvent::ALL;

    Ok(inertia::render(
        "Webhooks/Edit",
        props! { webhook, environments, events },
    ))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut webhook: Webhook,
    Valid(input): Valid<EditWebhook>,
) -> laravel::Result<Redirect> {
    let changes = audit::changes()
        .field("name", &webhook.name, &input.name)
        .field("url", &webhook.url, &input.url)
        .field(
            "environment",
            &environment_key(webhook.environment_id).await?,
            &environment_key(input.environment_id).await?,
        )
        .field("events", &*webhook.events, &input.events)
        .field("enabled", &webhook.enabled, &input.enabled);

    db::transaction(async |_| {
        update!(webhook {
            name: input.name,
            url: input.url,
            environment_id: input.environment_id,
            events: Json(input.events),
            enabled: input.enabled,
        })
        .await?;
        if !changes.is_empty() {
            audit::record(&user, "webhook.updated", &webhook, changes.into_value()).await?;
        }

        Ok(())
    })
    .await?;

    Ok(redirect!(show, &webhook))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, webhook: Webhook) -> laravel::Result<Redirect> {
    user.authorize(WebhookPolicy::delete, &webhook).await?;

    db::transaction(async |_| {
        audit::record(&user, "webhook.deleted", &webhook, json!({})).await?;
        webhook.delete().await
    })
    .await?;

    Ok(redirect!(index))
}
