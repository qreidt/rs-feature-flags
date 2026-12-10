use laravel::event::{Event, listener};

use crate::events::ExampleEvent;

pub mod flag_revisions;
pub mod sdk_payloads;

#[listener]
pub async fn handle_example(event: Event<ExampleEvent>) {
    tracing::info!(id = event.id, "Example event received");
}
