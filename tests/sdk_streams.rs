use std::future::{Future, IntoFuture};
use std::sync::Arc;

use app::actions::open_streams;
use app::actions::payloads::Payloads;
use app::listeners::sdk_payloads::{self, PayloadWatch};
use app::models::{Environment, Flag, FlagEnvironment, Project, SdkConnection};
use app::testing;
use laravel::cache;
use laravel::db;
use laravel::model::{create, update};
use laravel::task;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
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

/// The number of comment lines in the body, which is how keep-alives are sent.
fn comments(response: &TestResponse) -> usize {
    response.text().lines().filter(|line| line.starts_with(':')).count()
}

/// A row that has `checkout` off in `environment`, creating the flag the first time.
async fn checkout_off_in(environment: &Environment) -> laravel::Result<FlagEnvironment> {
    let flag = Flag::query().filter(Flag::key.eq("checkout")).first().await?;
    let flag = match flag {
        Some(flag) => flag,
        None => create!(Flag::factory() { key: "checkout" }).await?,
    };

    create!(FlagEnvironment {
        flag: &flag,
        environment,
        enabled: false,
    })
    .await
}

#[laravel::test]
async fn a_change_in_the_streams_environment_sends_its_etag(app: Application) -> laravel::Result<()> {
    let (production, connection) = connection_to("production").await?;
    let mut row = checkout_off_in(&production).await?;
    let before = payload_etag(&app, &connection).await;

    let response = open_while(&app, &connection, async {
        update!(row { enabled: true }).await?;
        app.tick(WATCH).await
    })
    .await?;

    let after = payload_etag(&app, &connection).await;
    assert_ne!(before, after);
    assert_eq!(etags(&response), [before, after]);

    Ok(())
}

#[laravel::test]
async fn a_change_in_another_environment_sends_nothing(app: Application) -> laravel::Result<()> {
    let (production, connection) = connection_to("production").await?;
    let staging = create!(Environment::factory() { key: "staging" }).await?;
    checkout_off_in(&production).await?;
    let mut row = checkout_off_in(&staging).await?;
    let version = sdk_payloads::version().await?;

    let response = open_while(&app, &connection, async {
        update!(row { enabled: true }).await?;
        assert!(
            sdk_payloads::version().await? > version,
            "staging moves the shared version"
        );
        app.tick(WATCH).await
    })
    .await?;

    assert_eq!(etags(&response), [payload_etag(&app, &connection).await]);

    Ok(())
}

/// Otherwise every stream would keep the payload it opened on, 600 KB with 1,000 flags, and each change elsewhere
/// makes a new one.
#[laravel::test]
async fn a_stream_lets_go_of_a_payload_that_was_built_again(app: Application) -> laravel::Result<()> {
    let (production, connection) = connection_to("production").await?;
    let payloads = laravel::resolve::<Payloads>().await?;
    let opened_on = Arc::downgrade(&payloads.current(production.id, None).await?);

    open_while(&app, &connection, async {
        create!(Environment::factory() { key: "staging" }).await?;
        app.tick(WATCH).await?;
        payloads.current(production.id, None).await?;
        assert!(opened_on.upgrade().is_none(), "the stream still holds the first build");

        Ok(())
    })
    .await?;

    Ok(())
}

#[laravel::test]
async fn a_stream_outlasts_a_cache_outage(app: Application) -> laravel::Result<()> {
    let (production, connection) = connection_to("production").await?;
    let mut row = checkout_off_in(&production).await?;
    let before = payload_etag(&app, &connection).await;
    let version = sdk_payloads::version().await?;

    let response = open_while(&app, &connection, async {
        testing::take_the_cache_down().await?;
        update!(row { enabled: true }).await?;
        app.tick(WATCH).await?;
        cache::put(sdk_payloads::VERSION, version, 1.hour()).await?;
        app.tick(WATCH).await
    })
    .await?;

    let after = payload_etag(&app, &connection).await;
    assert_eq!(etags(&response), [before, after]);

    Ok(())
}

/// A server that just started knows no connections yet. If that ended the streams, every app would reconnect once a
/// second until the database answers.
#[laravel::test]
async fn a_stream_outlasts_a_database_outage(app: Application) -> laravel::Result<()> {
    let (production, connection) = connection_to("production").await?;
    let mut row = checkout_off_in(&production).await?;

    let response = open_while(&app, &connection, async {
        let outage = testing::take_the_database_down();
        app.tick(WATCH).await?;
        drop(outage);
        update!(row { enabled: true }).await?;
        app.tick(WATCH).await
    })
    .await?;

    assert_eq!(etags(&response).len(), 2, "the change after the outage still arrives");

    Ok(())
}

#[laravel::test]
async fn a_stream_outlasts_a_failed_build(app: Application) -> laravel::Result<()> {
    let (production, connection) = connection_to("production").await?;
    let mut row = checkout_off_in(&production).await?;
    app.tick(WATCH).await?;
    let before = payload_etag(&app, &connection).await;

    let response = open_while(&app, &connection, async {
        update!(row { enabled: true }).await?;
        let outage = testing::take_the_database_down();
        app.tick(WATCH).await?;
        // The stream looks for its payload while there's no new one to have.
        task::sleep(100.milliseconds()).await;
        drop(outage);
        app.tick(WATCH).await
    })
    .await?;

    assert_eq!(etags(&response), [before, payload_etag(&app, &connection).await]);

    Ok(())
}

#[laravel::test]
async fn ticks_without_a_change_send_nothing(app: Application) -> laravel::Result<()> {
    let (_, connection) = connection_to("production").await?;

    let response = open_while(&app, &connection, async {
        for _ in 0..3 {
            app.tick(WATCH).await?;
        }
        Ok(())
    })
    .await?;

    assert_eq!(etags(&response).len(), 1);

    Ok(())
}

#[laravel::test]
async fn a_scoped_stream_ignores_other_projects_flags(app: Application) -> laravel::Result<()> {
    let production = create!(Environment::factory() { key: "production" }).await?;
    let checkout = create!(Project::factory() { key: "checkout" }).await?;
    let search = create!(Project::factory() { key: "search" }).await?;
    let connection = create!(SdkConnection::factory() {
        environment: &production,
        project_id: Some(checkout.id),
    })
    .await?;

    let response = open_while(&app, &connection, async {
        create!(Flag::factory() { key: "fuzzy-search", project_id: Some(search.id) }).await?;
        app.tick(WATCH).await?;
        create!(Flag::factory() { key: "checkout-redesign", project_id: Some(checkout.id) }).await?;
        app.tick(WATCH).await
    })
    .await?;

    assert_eq!(etags(&response).len(), 2, "only the checkout flag changes the stream");

    Ok(())
}

#[laravel::test]
async fn a_stream_stays_open_until_its_hour_is_up(app: Application) -> laravel::Result<()> {
    let (production, connection) = connection_to("production").await?;
    let mut row = checkout_off_in(&production).await?;

    let response = open(&app, &connection, async {
        app.travel(59.minutes());
        app.tick(WATCH).await?;
        update!(row { enabled: true }).await?;
        app.tick(WATCH).await?;
        app.travel(2.minutes());
        app.tick(WATCH).await
    })
    .await?;

    assert_eq!(etags(&response).len(), 2, "the change at 59 minutes still arrives");

    Ok(())
}

#[laravel::test]
async fn an_idle_stream_gets_no_comment_before_25_seconds(app: Application) -> laravel::Result<()> {
    let (_, connection) = connection_to("production").await?;

    let response = open_while(&app, &connection, async {
        task::sleep(20.seconds()).await;
        Ok(())
    })
    .await?;

    assert_eq!(comments(&response), 0);

    Ok(())
}

#[laravel::test]
async fn an_idle_stream_gets_a_comment_at_25_seconds(app: Application) -> laravel::Result<()> {
    let (_, connection) = connection_to("production").await?;

    let response = open_while(&app, &connection, async {
        task::sleep(26.seconds()).await;
        Ok(())
    })
    .await?;

    assert_eq!(comments(&response), 1);
    assert_eq!(etags(&response).len(), 1);

    Ok(())
}

const RECORD: &str = "record-open-streams";

#[laravel::test]
async fn the_open_count_rises_and_falls_with_a_stream(app: Application) -> laravel::Result<()> {
    let (environment, connection) = connection_to("production").await?;

    open(&app, &connection, async {
        app.tick(RECORD).await?;
        assert_eq!(open_streams::count_in(&environment).await?, 1);
        app.travel(2.hours());
        app.tick(WATCH).await
    })
    .await?;
    app.tick(RECORD).await?;

    let payloads = laravel::resolve::<PayloadWatch>().await?;
    assert!(payloads.open_counts().is_empty());
    assert_eq!(db::table("open_streams").count().await?, 0);

    Ok(())
}

async fn open_row(
    process: &str,
    connection: &SdkConnection,
    streams: i32,
    updated_at: Timestamp,
) -> laravel::Result<()> {
    db::table("open_streams")
        .insert(db::values! {
            process: process,
            sdk_connection_id: connection.id,
            streams: streams,
            updated_at: updated_at,
        })
        .await?;

    Ok(())
}

#[laravel::test]
async fn every_process_adds_its_streams_and_a_stale_row_is_left_out(app: Application) -> laravel::Result<()> {
    app.freeze_second();
    let (environment, connection) = connection_to("production").await?;
    let (_, elsewhere) = connection_to("staging").await?;
    let now = laravel::now().timestamp();
    open_row("server-a", &connection, 2, now).await?;
    open_row("server-b", &connection, 3, now).await?;
    // A process that stopped without cleaning up...
    open_row("server-c", &connection, 4, now - 2.minutes()).await?;
    open_row("server-a", &elsewhere, 5, now).await?;

    assert_eq!(open_streams::count_in(&environment).await?, 5);

    Ok(())
}

#[laravel::test]
async fn rows_not_updated_for_a_day_are_pruned(app: Application) -> laravel::Result<()> {
    app.freeze_second();
    let (_, connection) = connection_to("production").await?;
    let now = laravel::now().timestamp();
    open_row("gone", &connection, 1, now - 25.hours()).await?;
    open_row("live", &connection, 1, now).await?;

    open_streams::prune().await?;

    let processes: Vec<String> = db::table("open_streams").pluck("process").await?;
    assert_eq!(processes, ["live"]);

    Ok(())
}
