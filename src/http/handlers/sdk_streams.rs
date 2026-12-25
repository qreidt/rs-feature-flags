use laravel::http::sse::{Event, EventStream};
use laravel::prelude::*;
use serde_json::json;

use crate::actions::payloads::Payloads;
use crate::listeners::sdk_payloads::PayloadWatch;
use crate::models::SdkConnection;

/// Names the payload an app should hold: its ETag on connect, and the new one after each change.
/// The app fetches the payload itself from `sdk_payloads::show`, so there's one way to read flags.
pub async fn show(connection: SdkConnection, payloads: Inject<Payloads>, watch: Inject<PayloadWatch>) -> EventStream {
    let closes = laravel::now().plus(1.hours()).timestamp();

    EventStream::channel(async move |sender| {
        // Held until this future ends, which it does too when the client goes away...
        let _open = watch.open(connection.id);
        let (environment_id, project_id) = (connection.environment_id, connection.project_id);
        let mut held = payloads.current(environment_id, project_id).await?.etag.clone();
        sender.send(payload_event(&held)).await?;

        // Subscribing after the first event means any change from here on is in a later snapshot.
        let mut changes = watch.subscribe();
        while changes.changed().await.is_ok() {
            let snapshot = changes.borrow_and_update().clone();
            if !snapshot.connections.contains(&connection.id) {
                break;
            }
            // Another environment's change moves the shared version too, so compare ETags...
            let latest = payloads
                .as_of(snapshot.reading, environment_id, project_id)
                .await?
                .etag
                .clone();
            if latest != held {
                held = latest;
                sender.send(payload_event(&held)).await?;
            }
            if closes <= laravel::now().timestamp() {
                break;
            }
        }

        Ok(())
    })
    .keep_alive(25.seconds())
    // A plain end, rather than the `</stream>` event, lets `EventSource` reconnect on its own...
    .without_end_event()
}

fn payload_event(etag: &str) -> Event {
    Event::new("payload", Json(json!({ "etag": etag })))
}
