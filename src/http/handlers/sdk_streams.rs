use laravel::http::sse::{Event, EventStream};
use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::sdk_payloads;
use crate::listeners::sdk_payloads::{PayloadWatch, version};
use crate::models::SdkConnection;

/// Names the payload an app should hold: its ETag on connect, and the new one after each change.
/// The app fetches the payload itself from `sdk_payloads::show`, so there's one way to read flags.
pub async fn show(connection: SdkConnection) -> EventStream {
    let closes = laravel::now().plus(1.hours()).timestamp();

    EventStream::channel(async move |sender| {
        let mut connection = connection;
        let etag = current_etag(&mut connection, version().await?).await?;
        sender.send(payload_event(&etag)).await?;

        // Subscribing after the first event means any change from here on moves the version.
        let mut changes = laravel::resolve::<PayloadWatch>().await?.subscribe();
        while changes.changed().await.is_ok() {
            let snapshot = changes.borrow_and_update().clone();
            if !snapshot.connections.contains(&connection.id) {
                break;
            }
            if closes <= laravel::now().timestamp() {
                break;
            }
        }

        Ok(())
    })
    // A plain end, rather than the `</stream>` event, lets `EventSource` reconnect on its own...
    .without_end_event()
}

async fn current_etag(connection: &mut SdkConnection, version: i64) -> laravel::Result<String> {
    sdk_payloads::etag(&sdk_payloads::payload(connection, version).await?)
}

fn payload_event(etag: &str) -> Event {
    Event::new("payload", Json(json!({ "etag": etag })))
}
