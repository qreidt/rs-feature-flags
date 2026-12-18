use std::time::Instant;

use laravel::http::client;
use laravel::model::create;
use laravel::prelude::*;
use laravel::queue::{Attempt, Queueable, job};
use laravel::time::Span;

use crate::models::{Webhook, WebhookDelivery};

/// Posts one event to one webhook, signed the Standard Webhooks way, and records the attempt.
#[derive(Queueable)]
pub struct DeliverWebhook {
    /// Reloaded for each attempt, so a retry signs with the secret as it is then.
    pub webhook: Webhook,
    /// Such as `flags.published` or `ping`.
    pub event: String,
    /// The `webhook-id`, the same on every attempt.
    pub event_id: String,
    /// The JSON exactly as signed and sent.
    pub body: String,
}

/// The wait after a failed attempt, or `None` once the fifth has failed. The dashboard reads it
/// to say when a failing webhook tries again.
pub fn retry_after(attempt: u32) -> Option<Span> {
    match attempt {
        1 => Some(1.minutes()),
        2 => Some(5.minutes()),
        3 => Some(30.minutes()),
        4 => Some(2.hours()),
        _ => None,
    }
}

// Failures release themselves on `retry_after`, counting toward `tries`. `backoff` only spaces out
// an error of our own, such as the database being down.
#[job(name = "webhooks.deliver", tries = 5, backoff = 1.minutes())]
impl DeliverWebhook {
    async fn handle(self, attempt: &Attempt) -> laravel::Result<()> {
        // A ping still goes, so an admin can test a webhook before enabling it.
        if !self.webhook.enabled && self.event != "ping" {
            attempt.delete();
            return Ok(());
        }

        let timestamp = laravel::now().timestamp().as_second();
        let started = Instant::now();
        let response = client::post(&self.webhook.url)
            .header("webhook-id", &self.event_id)
            .header("webhook-timestamp", timestamp.to_string())
            .header(
                "webhook-signature",
                Webhook::signature(&self.webhook.secret, &self.event_id, timestamp, &self.body),
            )
            .body(self.body, "application/json")
            .timeout(10.seconds())
            .await;
        let duration_ms = i32::try_from(started.elapsed().as_millis()).unwrap_or(i32::MAX);

        let (status_code, error) = match &response {
            Ok(response) => (Some(i32::from(response.status().as_u16())), None),
            Err(error) if error.is_timeout() => (None, Some("Timed out after 10 seconds".to_owned())),
            Err(error) => (None, Some(error.to_string())),
        };
        create!(WebhookDelivery {
            webhook: &self.webhook,
            event: &self.event,
            event_id: &self.event_id,
            attempt: i32::try_from(attempt.number()).unwrap_or(i32::MAX),
            status_code,
            error: error.clone(),
            duration_ms,
            created_at: laravel::now().timestamp(),
        })
        .await?;

        if response.as_ref().is_ok_and(client::Response::successful) {
            return Ok(());
        }
        match retry_after(attempt.number()) {
            Some(wait) => attempt.release(wait),
            None => attempt.fail(laravel::Error::msg(format!(
                "Gave up delivering {} to webhook {} after {} attempts: {}",
                self.event,
                self.webhook.id,
                attempt.number(),
                error.unwrap_or_else(|| format!("it answered {}", status_code.unwrap_or_default())),
            ))),
        }

        Ok(())
    }
}
