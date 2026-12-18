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
        let payloads = laravel::resolve::<PayloadWatch>().await?;
        // Held until this future ends, which it does too when the client goes away...
        let _open = payloads.open(connection.id);
        let mut version = version().await?;
        let mut etag = current_etag(&mut connection, version).await?;
        sender.send(payload_event(&etag)).await?;

        // Subscribing after the first event means any change from here on moves the version.
        let mut changes = payloads.subscribe();
        while changes.changed().await.is_ok() {
            let snapshot = changes.borrow_and_update().clone();
            if !snapshot.connections.contains(&connection.id) {
                break;
            }
            // Another environment's change moves the shared version too, so compare ETags...
            if snapshot.version != version {
                version = snapshot.version;
                let latest = current_etag(&mut connection, version).await?;
                if latest != etag {
                    etag = latest;
                    sender.send(payload_event(&etag)).await?;
                }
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

async fn current_etag(connection: &mut SdkConnection, version: i64) -> laravel::Result<String> {
    sdk_payloads::etag(&sdk_payloads::payload(connection, version).await?)
}

fn payload_event(etag: &str) -> Event {
    Event::new("payload", Json(json!({ "etag": etag })))
}
