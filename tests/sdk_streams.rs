use std::future::{Future, IntoFuture};

use app::listeners::sdk_payloads::PayloadWatch;
use app::models::{Environment, Flag, SdkConnection};
use laravel::model::create;
use laravel::task;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::Value;

const WATCH: &str = "watch-sdk-payloads";

async fn connection_to(key: &str) -> laravel::Result<(Environment, SdkConnection)> {
    let environment = create!(Environment::factory() { key }).await?;
    let connection = create!(SdkConnection::factory() { environment: &environment }).await?;

    Ok((environment, connection))
}

fn stream(connection: &SdkConnection) -> String {
    format!("/api/sdk/{}/stream", connection.client_key)
}

/// Opens the connection's stream and runs `script` once the stream is listening. The script
/// has to end the stream, or the test client never finishes reading the body.
async fn open(
    app: &Application,
    connection: &SdkConnection,
    script: impl Future<Output = laravel::Result<()>>,
) -> laravel::Result<TestResponse> {
    let scripted = async {
        listening().await?;
        script.await
    };
    let (response, scripted) = task::timeout(40.seconds(), async {
        tokio::join!(app.get(stream(connection)).into_future(), scripted)
    })
    .await?;
    scripted?;

    Ok(response)
}

/// Like `open`, then ends the stream by moving past its hour.
async fn open_while(
    app: &Application,
    connection: &SdkConnection,
    script: impl Future<Output = laravel::Result<()>>,
) -> laravel::Result<TestResponse> {
    open(app, connection, async {
        script.await?;
        app.travel(2.hours());
        app.tick(WATCH).await
    })
    .await
}

/// Waits until a stream has sent its first event and subscribed to the watcher.
async fn listening() -> laravel::Result<()> {
    let payloads = laravel::resolve::<PayloadWatch>().await?;
    for _ in 0..1_000 {
        if payloads.streams() > 0 {
            return Ok(());
        }
        task::sleep(10.milliseconds()).await;
    }

    panic!("no stream started listening");
}

/// The ETags of the body's `payload` events, in order.
fn etags(response: &TestResponse) -> Vec<String> {
    response
        .text()
        .split("\n\n")
        .filter_map(|event| {
            let mut name = None;
            let mut data = None;
            for line in event.lines() {
                if let Some(value) = line.strip_prefix("event:") {
                    name = Some(value.trim());
                } else if let Some(value) = line.strip_prefix("data:") {
                    data = Some(value.trim());
                }
            }
            if name != Some("payload") {
                return None;
            }
            let data: Value = serde_json::from_str(data?).expect("an event's data is JSON");

            Some(data["etag"].as_str().expect("the event names an etag").to_owned())
        })
        .collect()
}

async fn payload_etag(app: &Application, connection: &SdkConnection) -> String {
    app.get(format!("/api/sdk/{}", connection.client_key))
        .await
        .assert_ok()
        .header("etag")
        .expect("the payload has an etag")
        .to_owned()
}

#[laravel::test]
async fn a_stream_opens_on_the_payloads_etag(app: Application) -> laravel::Result<()> {
    let (_, connection) = connection_to("production").await?;
    create!(Flag::factory() { key: "checkout" }).await?;

    let response = open_while(&app, &connection, async { Ok(()) }).await?;

    response
        .assert_ok()
        .assert_header_contains("content-type", "text/event-stream");
    assert_eq!(etags(&response), [payload_etag(&app, &connection).await]);

    Ok(())
}

#[laravel::test]
async fn an_unknown_key_is_not_found(app: Application) -> laravel::Result<()> {
    app.get("/api/sdk/sdk-nope/stream").await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn a_stream_ends_an_hour_after_it_opens(app: Application) -> laravel::Result<()> {
    let (_, connection) = connection_to("production").await?;

    let response = open(&app, &connection, async {
        app.travel(61.minutes());
        app.tick(WATCH).await
    })
    .await?;

    assert_eq!(etags(&response).len(), 1);
    assert!(
        !response.text().contains("</stream>"),
        "the stream ends without an end event, so EventSource reconnects"
    );

    Ok(())
}

#[laravel::test]
async fn deleting_the_connection_ends_its_stream(app: Application) -> laravel::Result<()> {
    let (_, connection) = connection_to("production").await?;

    let response = open(&app, &connection, async {
        connection.clone().delete().await?;
        app.tick(WATCH).await
    })
    .await?;

    assert_eq!(etags(&response).len(), 1);

    Ok(())
}
