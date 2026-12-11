use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use hmac::{Hmac, KeyInit, Mac};
use laravel::auth::policy;
use laravel::crypt::Encrypted;
use laravel::db::Json;
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::str;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use sha2::Sha256;

use crate::models::{Environment, User, WebhookDelivery};

/// A URL that hears about changes, such as a deploy bot or a cache purge, signed with its own
/// secret.
#[model]
pub struct Webhook {
    pub id: u64,
    pub name: String,
    pub url: String,
    /// `None` hears every environment.
    pub environment_id: Option<u64>,
    pub events: Json<Vec<WebhookEvent>>,
    /// Encrypted rather than hashed: each delivery is signed with it. Pages get it as its own prop.
    #[serde(skip)]
    pub secret: Encrypted<String>,
    #[default]
    pub enabled: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub environment: BelongsTo<Option<Environment>>,
    #[has_many]
    pub deliveries: HasMany<WebhookDelivery>,
}

/// What a webhook can hear about, by the name its deliveries carry.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
pub enum WebhookEvent {
    /// A published revision changed an environment.
    #[serde(rename = "flags.published")]
    FlagsPublished,
    /// A saved group was created, changed or deleted.
    #[serde(rename = "saved_group.updated")]
    SavedGroupUpdated,
}

impl WebhookEvent {
    /// In the order the form offers them.
    pub const ALL: [WebhookEvent; 2] = [Self::FlagsPublished, Self::SavedGroupUpdated];
}

impl WebhookEvent {
    /// The name deliveries carry, as Serde writes it.
    pub fn name(self) -> &'static str {
        match self {
            Self::FlagsPublished => "flags.published",
            Self::SavedGroupUpdated => "saved_group.updated",
        }
    }
}

impl Webhook {
    /// `whsec_` and 32 letters and digits. Those are valid base64 for 24 bytes, the key
    /// Standard Webhooks libraries read from a secret, so receivers can verify with one.
    pub fn new_secret() -> String {
        format!("whsec_{}", str::random(32))
    }

    /// The Standard Webhooks `webhook-signature` of one delivery: `v1,` and the base64
    /// HMAC-SHA256 of `{id}.{timestamp}.{body}`, keyed with the base64 after `whsec_`.
    pub fn signature(secret: &str, id: &str, timestamp: i64, body: &str) -> String {
        let key = BASE64
            .decode(secret.trim_start_matches("whsec_"))
            .expect("a webhook secret is base64 after its prefix");
        let mut mac = Hmac::<Sha256>::new_from_slice(&key).expect("HMAC accepts keys of any length");
        mac.update(format!("{id}.{timestamp}.{body}").as_bytes());

        format!("v1,{}", BASE64.encode(mac.finalize().into_bytes()))
    }
}

/// Only admins see or change webhooks: their secrets sign what receivers trust.
pub struct WebhookPolicy;

#[policy]
impl WebhookPolicy {
    pub fn view_any(user: &User) -> bool {
        user.is_admin()
    }

    pub fn create(user: &User) -> bool {
        user.is_admin()
    }

    pub fn update(user: &User, _webhook: &Webhook) -> bool {
        user.is_admin()
    }

    pub fn delete(user: &User, _webhook: &Webhook) -> bool {
        user.is_admin()
    }
}

#[factory(Webhook)]
pub struct WebhookFactory;

impl WebhookFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Webhook> {
        create!(Webhook {
            name: fake.company(),
            url: format!("{}/hooks/flags", fake.url()),
            events: Json(vec![WebhookEvent::FlagsPublished]),
            secret: Webhook::new_secret(),
        })
    }
}
