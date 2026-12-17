use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::str;
use laravel::time::Timestamp;

use crate::models::Webhook;

/// One attempt to deliver an event to a webhook, written by `DeliverWebhook` and never changed
/// after.
#[model]
pub struct WebhookDelivery {
    pub id: u64,
    pub webhook_id: u64,
    /// Such as `flags.published` or `ping`.
    pub event: String,
    /// The event's `webhook-id`, the same on every attempt and every webhook it went to.
    pub event_id: String,
    /// From 1.
    pub attempt: i32,
    /// `None` when no response arrived, such as a timeout.
    pub status_code: Option<i32>,
    /// Why no response arrived.
    pub error: Option<String>,
    pub duration_ms: i32,
    pub created_at: Timestamp,

    #[belongs_to]
    pub webhook: BelongsTo<Webhook>,
}

impl WebhookDelivery {
    /// A 2xx answer, as `DeliverWebhook` counts one.
    pub fn succeeded(&self) -> bool {
        self.error.is_none() && self.status_code.is_some_and(|code| (200..300).contains(&code))
    }
}

#[factory(WebhookDelivery)]
pub struct WebhookDeliveryFactory;

impl WebhookDeliveryFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<WebhookDelivery> {
        create!(WebhookDelivery {
            webhook: Webhook::factory(),
            event: "flags.published",
            event_id: format!("msg_{}", str::random(24)),
            attempt: 1,
            status_code: Some(200),
            duration_ms: 120,
            created_at: laravel::now().timestamp(),
        })
    }
}
