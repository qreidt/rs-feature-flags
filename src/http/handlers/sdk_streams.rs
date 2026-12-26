use std::time::Instant;

use laravel::http::sse::{Event, EventStream};
use laravel::prelude::*;
use serde_json::json;

use crate::actions::payloads::Payloads;
use crate::actions::readers::Readers;
use crate::listeners::sdk_payloads::PayloadWatch;

/// Names the payload an app should hold: its ETag on connect, and the new one after each change.
/// The app fetches the payload itself from `sdk_payloads::show`, so there's one way to read flags.
pub async fn show(
    Params(client_key): Params<String>,
    readers: Inject<Readers>,
    payloads: Inject<Payloads>,
    watch: Inject<PayloadWatch>,
) -> laravel::Result<EventStream> {
    let connection = readers.connection(&client_key).await?;
    let opened = Instant::now();
    let closes = laravel::now().plus(1.hours()).timestamp();

    let stream = EventStream::channel(async move |sender| {
        // Held until this future ends, which it does too when the client goes away...
        let _open = watch.open(connection.id);
        let (environment_id, project_id) = (connection.environment_id, connection.project_id);
        let mut held = payloads.current(environment_id, project_id).await?.etag.clone();
        sender.send(payload_event(&held)).await?;

        // Subscribing after the first event means any change from here on is in a later reading.
        let mut changes = watch.subscribe();
        while changes.changed().await.is_ok() {
            let reading = *changes.borrow_and_update();
            if readers.lost(&connection, opened) {
                break;
            }
            // Another environment's change moves the shared version too, so compare ETags...
            let latest = payloads.as_of(reading, environment_id, project_id).await?.etag.clone();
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
    .without_end_event();

    Ok(stream)
}

fn payload_event(etag: &str) -> Event {
    Event::new("payload", Json(json!({ "etag": etag })))
}
