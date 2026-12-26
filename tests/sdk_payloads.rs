use std::io::Read;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use app::actions::payloads::{Payloads, shared_key};
use app::actions::{reader_usage, revisions};
use app::evaluation::{Payload, Reason, evaluate};
use app::listeners::sdk_payloads::{self, Reading};
use app::models::{
    ApiKey, Condition, Environment, Flag, FlagEnvironment, Operator, Project, ReaderUsage, SavedGroup, SdkConnection,
    TargetingRule, User, ValueType,
};
use app::{seeders, testing};
use flate2::read::GzDecoder;
use laravel::cache;
use laravel::db::{self, Json};
use laravel::model::{create, update};
use laravel::testing::TestRequest;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde_json::{Map, Value, json};

#[test]
fn the_fixture_round_trips_through_payload() {
    let fixture: Value = serde_json::from_str(include_str!("fixtures/sdk-payload.json")).expect("the fixture is JSON");

    let payload: Payload = serde_json::from_value(fixture.clone()).expect("the fixture is a payload");

    assert_eq!(payload.environment, "production");
    assert_eq!(
        payload.features.keys().collect::<Vec<_>>(),
        [
            "beta-banner",
            "checkout-redesign",
            "max-upload-mb",
            "pricing-config",
            "welcome-message"
        ]
    );
    assert_eq!(
        payload.saved_groups.keys().collect::<Vec<_>>(),
        ["beta-testers", "internal-staff"]
    );
    assert_eq!(serde_json::to_value(&payload).expect("a payload serializes"), fixture);
}

async fn connection_to(key: &str) -> laravel::Result<(Environment, SdkConnection)> {
    let environment = create!(Environment::factory() { key }).await?;
    let connection = create!(SdkConnection::factory() { environment: &environment }).await?;

    Ok((environment, connection))
}

const WATCH: &str = "watch-sdk-payloads";

fn endpoint(connection: &SdkConnection) -> String {
    format!("/api/sdk/{}", connection.client_key)
}

#[laravel::test]
async fn a_key_serves_every_flag_sorted_by_key(app: Application) -> laravel::Result<()> {
    let (_, connection) = connection_to("production").await?;
    for key in ["zeta", "alpha", "mid"] {
        create!(Flag::factory() { key }).await?;
    }

    let response = app.get(endpoint(&connection)).await;

    response
        .assert_ok()
        .assert_json(json!({ "environment": "production" }))
        .assert_json_path("features.alpha.key", "alpha");
    let body = response.text();
    let positions: Vec<usize> = ["\"alpha\"", "\"mid\"", "\"zeta\""]
        .iter()
        .map(|key| body.find(key).expect("every flag is in the body"))
        .collect();
    assert!(positions.is_sorted(), "flags come sorted by key: {body}");
    let payload: Payload = serde_json::from_str(&body)?;
    assert_eq!(payload.features.len(), 3);

    Ok(())
}

#[laravel::test]
async fn rules_come_in_position_order_as_stored(app: Application) -> laravel::Result<()> {
    let (production, connection) = connection_to("production").await?;
    let flag = create!(Flag::factory() {
        key: "checkout",
        default_value: json!(false),
    })
    .await?;
    let row = create!(FlagEnvironment {
        flag: &flag,
        environment: &production,
        enabled: true,
    })
    .await?;

    let third = create!(TargetingRule::factory() {
        flag_environment: &row,
        position: 3,
        value: json!(false),
    })
    .await?;
    let conditions = Json(vec![Condition::new("country", Operator::In, &["BR", "PT"])]);
    let first = create!(TargetingRule::factory() {
        flag_environment: &row,
        position: 1,
        conditions,
        value: json!(true),
    })
    .await?;
    let second = create!(TargetingRule::factory() {
        flag_environment: &row,
        position: 2,
        conditions: Json(vec![]),
        rollout_percentage: 25,
        hash_attribute: "account_id",
        value: json!(true),
    })
    .await?;

    app.get(endpoint(&connection))
        .await
        .assert_ok()
        .assert_json_count_at("features.checkout.rules", 3)
        .assert_json(json!({
            "features": {
                "checkout": {
                    "key": "checkout",
                    "enabled": true,
                    "default_value": false,
                    "rules": [
                        {
                            "id": first.id,
                            "conditions": [{ "attribute": "country", "operator": "in", "values": ["BR", "PT"] }],
                            "value": true,
                        },
                        {
                            "id": second.id,
                            "conditions": [],
                            "rollout": { "percentage": 25, "hash_attribute": "account_id" },
                            "value": true,
                        },
                        {
                            "id": third.id,
                            "conditions": [{ "attribute": "country", "operator": "equals", "values": ["BR"] }],
                            "value": false,
                        },
                    ],
                },
            },
        }))
        .assert_json_missing_path("features.checkout.rules.0.rollout");

    Ok(())
}

#[laravel::test]
async fn an_off_flag_and_a_flag_without_a_row_have_no_rules_or_default(app: Application) -> laravel::Result<()> {
    let (production, connection) = connection_to("production").await?;
    let off = create!(Flag::factory() { key: "off" }).await?;
    let row = create!(FlagEnvironment {
        flag: &off,
        environment: &production,
        enabled: false,
    })
    .await?;
    create!(TargetingRule::factory() { flag_environment: &row }).await?;
    create!(Flag::factory() { key: "missing" }).await?;

    app.get(endpoint(&connection))
        .await
        .assert_ok()
        .assert_json(json!({
            "features": {
                "off": { "key": "off", "enabled": false },
                "missing": { "key": "missing", "enabled": false },
            },
        }))
        .assert_json_count_at("features.off.rules", 0)
        .assert_json_count_at("features.missing.rules", 0)
        .assert_json_missing_path("features.off.default_value")
        .assert_json_missing_path("features.missing.default_value");

    Ok(())
}

/// Without it, SDKs before 0.3.1 give `undefined`.
#[laravel::test]
async fn an_on_flag_sends_a_default_of_null(app: Application) -> laravel::Result<()> {
    let (production, connection) = connection_to("production").await?;
    let flag = create!(Flag::factory().json() { key: "limits", default_value: Value::Null }).await?;
    create!(FlagEnvironment {
        flag: &flag,
        environment: &production,
        enabled: true,
    })
    .await?;

    let served = app.get(endpoint(&connection)).await.json();

    assert_eq!(
        served["features"]["limits"],
        json!({ "key": "limits", "enabled": true, "default_value": null, "rules": [] })
    );

    Ok(())
}

#[laravel::test]
async fn other_environments_rules_never_appear(app: Application) -> laravel::Result<()> {
    let (production, connection) = connection_to("production").await?;
    let staging = create!(Environment::factory() { key: "staging" }).await?;

    let shared = create!(Flag::factory() { key: "shared" }).await?;
    let ours = create!(FlagEnvironment {
        flag: &shared,
        environment: &production,
        enabled: true,
    })
    .await?;
    let theirs = create!(FlagEnvironment {
        flag: &shared,
        environment: &staging,
        enabled: true,
    })
    .await?;
    let our_rule = create!(TargetingRule::factory() { flag_environment: &ours }).await?;
    create!(TargetingRule::factory() { flag_environment: &theirs }).await?;

    let beta = create!(Flag::factory() { key: "beta" }).await?;
    let staging_row = create!(FlagEnvironment {
        flag: &beta,
        environment: &staging,
        enabled: true,
    })
    .await?;
    create!(TargetingRule::factory() { flag_environment: &staging_row }).await?;

    app.get(endpoint(&connection))
        .await
        .assert_ok()
        .assert_json_count_at("features.shared.rules", 1)
        .assert_json_path("features.shared.rules.0.id", our_rule.id)
        .assert_json_path("features.beta.enabled", false)
        .assert_json_count_at("features.beta.rules", 0);

    Ok(())
}

#[laravel::test]
async fn an_unknown_key_is_not_found(app: Application) -> laravel::Result<()> {
    connection_to("production").await?;

    app.get("/api/sdk/sdk-nope").await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn the_payload_is_cacheable(app: Application) -> laravel::Result<()> {
    let (_, connection) = connection_to("production").await?;
    create!(Flag::factory() { key: "checkout" }).await?;

    let response = app.get(endpoint(&connection)).await;

    response
        .assert_ok()
        .assert_header_contains("cache-control", "public")
        .assert_header_contains("cache-control", "max-age=30")
        .assert_header_present("etag");
    let etag = response.header("etag").expect("an etag").to_owned();

    let unchanged = app.get(endpoint(&connection)).header("if-none-match", &etag).await;
    unchanged
        .assert_not_modified()
        .assert_header("etag", &etag)
        .assert_header_contains("cache-control", "max-age=30");
    assert_eq!(unchanged.text(), "");

    Ok(())
}

#[laravel::test]
async fn an_app_can_send_its_etag_weak_strong_or_among_others(app: Application) -> laravel::Result<()> {
    let (_, connection) = connection_to("production").await?;
    let response = app.get(endpoint(&connection)).await;
    let etag = response.header("etag").expect("an etag");
    let strong = etag.strip_prefix("W/").expect("a weak etag");

    for held in [etag, strong, &format!("\"older\", {etag}"), "*"] {
        app.get(endpoint(&connection))
            .header("if-none-match", held)
            .await
            .assert_not_modified();
    }
    app.get(endpoint(&connection))
        .header("if-none-match", "\"older\"")
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn an_app_that_takes_gzip_gets_the_same_payload_compressed(app: Application) -> laravel::Result<()> {
    let (_, connection) = connection_to("production").await?;
    for n in 0..50 {
        create!(Flag::factory() { key: format!("flag-{n}") }).await?;
    }
    let read = || app.get(endpoint(&connection));

    let plain = read().await;
    let compressed = read().header("accept-encoding", "gzip, deflate, br").await;
    let etag = plain.header("etag").expect("an etag");
    let unchanged = read()
        .header("accept-encoding", "gzip")
        .header("if-none-match", etag)
        .await;

    plain.assert_ok().assert_header_missing("content-encoding");
    compressed
        .assert_ok()
        .assert_header("content-type", "application/json")
        .assert_header("content-encoding", "gzip");
    let mut unpacked = String::new();
    GzDecoder::new(&compressed.bytes()[..]).read_to_string(&mut unpacked)?;
    assert_eq!(unpacked, plain.text());
    assert!(compressed.bytes().len() < plain.bytes().len() / 5);
    unchanged.assert_not_modified();
    for response in [&plain, &compressed, &unchanged] {
        response
            .assert_header("etag", etag)
            .assert_header_contains("vary", "accept-encoding");
    }

    Ok(())
}

#[laravel::test]
async fn an_app_that_refuses_gzip_gets_plain_json(app: Application) -> laravel::Result<()> {
    let (_, connection) = connection_to("production").await?;

    for (accepted, encoding) in [
        ("br;q=1.0, GZIP;q=0.5", Some("gzip")),
        ("*", Some("gzip")),
        ("br", None),
        ("gzip;q=0", None),
        ("gzip;q=0.0, *", None),
        ("*;q=0", None),
    ] {
        let response = app.get(endpoint(&connection)).header("accept-encoding", accepted).await;

        assert_eq!(response.assert_ok().header("content-encoding"), encoding, "{accepted}");
    }

    Ok(())
}

#[laravel::test]
async fn a_payload_over_a_megabyte_has_an_etag_too(app: Application) -> laravel::Result<()> {
    let (_, connection) = connection_to("production").await?;
    let long = "x".repeat(1024 * 1024);
    create!(Flag::factory().string() { key: "terms", default_value: json!(long) }).await?;

    let response = app.get(endpoint(&connection)).await;
    let etag = response.header("etag").expect("an etag");

    app.get(endpoint(&connection))
        .header("if-none-match", etag)
        .await
        .assert_not_modified();

    Ok(())
}

#[laravel::test]
async fn a_browser_on_another_origin_can_read_the_etag(app: Application) -> laravel::Result<()> {
    let (_, connection) = connection_to("production").await?;

    app.get(endpoint(&connection))
        .header("origin", "https://app.example.com")
        .await
        .assert_ok()
        .assert_header("access-control-allow-origin", "*")
        .assert_header_contains("access-control-expose-headers", "etag");

    Ok(())
}

#[laravel::test]
async fn the_served_payload_evaluates_like_the_flag_page(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;
    let connection = SdkConnection::query().first_or_fail().await?;
    let launch_markets = TargetingRule::query()
        .order_by(TargetingRule::id.asc())
        .first_or_fail()
        .await?;

    let payload: Payload = serde_json::from_str(&app.get(endpoint(&connection)).await.text())?;

    let attributes: Map<String, Value> = serde_json::from_value(json!({ "country": "BR" }))?;
    let evaluation = evaluate(
        &payload.features["checkout-redesign"],
        &attributes,
        &payload.saved_groups,
    );
    assert_eq!(payload.environment, "development");
    assert_eq!(evaluation.value, Some(json!(true)));
    assert_eq!(
        evaluation.reason,
        Reason::Rule {
            rule_id: launch_markets.id
        }
    );

    Ok(())
}

/// Creates a flag without moving the version, as a process that dies right after its commit does.
async fn unannounced(key: &str) -> laravel::Result<()> {
    create!(Flag {
        key,
        value_type: ValueType::Boolean,
        default_value: json!(false),
    })
    .quietly()
    .await?;

    Ok(())
}

#[laravel::test]
async fn a_read_needs_neither_the_database_nor_the_cache(app: Application) -> laravel::Result<()> {
    let (_, connection) = connection_to("production").await?;
    create!(Flag::factory() { key: "checkout" }).await?;
    app.tick(WATCH).await?;

    let _outage = testing::take_the_database_down();
    testing::take_the_cache_down().await?;

    app.get(endpoint(&connection))
        .await
        .assert_ok()
        .assert_json_path("features.checkout.key", "checkout")
        .assert_nothing_reported();

    Ok(())
}

#[laravel::test]
async fn a_change_waits_for_the_next_tick_unless_the_reader_refreshes(app: Application) -> laravel::Result<()> {
    let (mut production, connection) = connection_to("production").await?;
    app.tick(WATCH).await?;

    for (key, cache_control) in [("prod", "max-age=0"), ("live", "no-store, No-Cache")] {
        let before = production.key.clone();
        update!(production { key }).await?;

        app.get(endpoint(&connection))
            .header("cache-control", "max-age=30")
            .await
            .assert_json_path("environment", before);
        app.get(endpoint(&connection))
            .header("cache-control", cache_control)
            .await
            .assert_json_path("environment", key);
    }

    Ok(())
}

#[laravel::test]
async fn a_payload_stays_in_memory_for_an_hour(app: Application) -> laravel::Result<()> {
    let (_, connection) = connection_to("production").await?;
    assert!(flag_keys(payload(&app, &connection).await?).is_empty());
    unannounced("checkout").await?;

    app.travel(59.minutes());
    assert!(flag_keys(payload(&app, &connection).await?).is_empty());

    app.travel(2.minutes());
    assert_eq!(flag_keys(payload(&app, &connection).await?), ["checkout"]);

    Ok(())
}

#[laravel::test]
async fn changes_between_two_ticks_share_one_build(app: Application) -> laravel::Result<()> {
    let (_, connection) = connection_to("production").await?;
    app.tick(WATCH).await?;
    for key in ["banner", "checkout", "search"] {
        create!(Flag::factory() { key }).await?;
    }

    let builds = testing::count_reads_of("flags");
    for _ in 0..2 {
        assert_eq!(
            flag_keys(payload(&app, &connection).await?),
            ["banner", "checkout", "search"]
        );
    }

    assert_eq!(builds.load(Ordering::Relaxed), 1);

    Ok(())
}

#[laravel::test]
async fn a_shared_payload_that_cannot_be_read_is_built_again(app: Application) -> laravel::Result<()> {
    let (production, connection) = connection_to("production").await?;
    create!(Flag::factory() { key: "checkout" }).await?;

    for unreadable in [json!("not a payload"), json!(5)] {
        sdk_payloads::bump().await?;
        let key = shared_key(sdk_payloads::version().await?, (production.id, None));
        cache::put(&key, &unreadable, 1.minute()).await?;

        assert_eq!(flag_keys(payload(&app, &connection).await?), ["checkout"]);
        assert_ne!(
            cache::get(&key).await?,
            Some(unreadable),
            "the new build took its place"
        );
    }

    Ok(())
}

#[laravel::test]
async fn a_payload_nobody_reads_any_more_leaves_memory(app: Application) -> laravel::Result<()> {
    let (production, connection) = connection_to("production").await?;
    app.tick(WATCH).await?;
    let payloads = laravel::resolve::<Payloads>().await?;
    let kept = Arc::downgrade(&payloads.current(production.id, None).await?);

    app.tick(WATCH).await?;
    assert!(kept.upgrade().is_some());
    connection.delete().await?;
    app.tick(WATCH).await?;

    assert!(kept.upgrade().is_none());

    Ok(())
}

#[laravel::test]
async fn a_change_shows_up_after_the_cache_lost_the_version(app: Application) -> laravel::Result<()> {
    let (_, connection) = connection_to("production").await?;
    assert!(flag_keys(payload(&app, &connection).await?).is_empty());
    let before = sdk_payloads::version().await?;

    cache::forget(sdk_payloads::VERSION).await?;
    create!(Flag::factory() { key: "checkout" }).await?;

    assert_eq!(flag_keys(payload(&app, &connection).await?), ["checkout"]);
    assert!(sdk_payloads::version().await? > before);

    Ok(())
}

#[laravel::test]
async fn a_change_made_while_the_cache_is_down_shows_up_once_it_is_back(app: Application) -> laravel::Result<()> {
    let (_, connection) = connection_to("production").await?;
    assert!(flag_keys(payload(&app, &connection).await?).is_empty());
    let version = sdk_payloads::version().await?;

    testing::take_the_cache_down().await?;
    create!(Flag::factory() { key: "checkout" }).await?;
    assert!(
        flag_keys(payload(&app, &connection).await?).is_empty(),
        "the payload in memory"
    );

    cache::put(sdk_payloads::VERSION, version, 1.hour()).await?;
    assert_eq!(flag_keys(payload(&app, &connection).await?), ["checkout"]);

    Ok(())
}

#[laravel::test]
async fn an_outage_of_the_cache_is_reported_once(app: Application) -> laravel::Result<()> {
    let (_, connection) = connection_to("production").await?;
    app.tick(WATCH).await?;

    for _ in 0..2 {
        testing::take_the_cache_down().await?;
        refresh(&app, &connection)
            .await
            .assert_ok()
            .assert_reported::<serde_json::Error>();
        refresh(&app, &connection).await.assert_ok().assert_nothing_reported();

        cache::forget(sdk_payloads::VERSION).await?;
        app.tick(WATCH).await?;
    }

    Ok(())
}

fn without_redis() -> Application {
    testing::configure()
        .with_envs([("CACHE_STORE", "redis"), ("REDIS_URL", "redis://127.0.0.1:1")])
        .create()
}

#[laravel::test(app = without_redis)]
async fn payloads_are_served_when_redis_was_never_there(app: Application) -> laravel::Result<()> {
    let (_, connection) = connection_to("production").await?;
    unannounced("checkout").await?;

    let asked = Instant::now();
    for _ in 0..3 {
        refresh(&app, &connection)
            .await
            .assert_ok()
            .assert_json_path("features.checkout.key", "checkout");
    }
    assert!(asked.elapsed() < Duration::from_secs(1), "no reader waits for Redis");

    Ok(())
}

#[laravel::test]
async fn a_reader_with_an_old_version_takes_the_newer_payload(_app: Application) -> laravel::Result<()> {
    let (production, _) = connection_to("production").await?;
    let payloads = laravel::resolve::<Payloads>().await?;
    let before = Reading::take().await?;
    create!(Flag::factory() { key: "checkout" }).await?;
    let newest = payloads.current(production.id, None).await?;

    let served = payloads.as_of(before, production.id, None).await?;

    assert!(Arc::ptr_eq(&served, &newest));

    Ok(())
}

#[laravel::test]
async fn a_known_key_is_found_in_memory(app: Application) -> laravel::Result<()> {
    let (_, connection) = connection_to("production").await?;
    app.tick(WATCH).await?;

    let lookups = testing::count_reads_of("sdk_connections");
    app.get(endpoint(&connection)).await.assert_ok();

    assert_eq!(lookups.load(Ordering::Relaxed), 0);

    Ok(())
}

#[laravel::test]
async fn a_new_key_works_before_the_next_tick(app: Application) -> laravel::Result<()> {
    app.tick(WATCH).await?;
    let (_, connection) = connection_to("production").await?;

    app.get(endpoint(&connection)).await.assert_ok();

    Ok(())
}

/// What the application reported. A response keeps its own reports, and a tick has none.
#[derive(Clone, Default)]
struct Reports(Arc<Mutex<Vec<String>>>);

fn keeping_reports() -> Application {
    let reports = Reports::default();
    let kept = reports.clone();

    testing::configure()
        .with_errors(move |errors, _| {
            errors.report_all(move |error| kept.0.lock().expect("no test panicked").push(error.to_string()));
        })
        .with_services(|app| {
            app.instance(reports);
        })
        .create()
}

#[laravel::test(app = keeping_reports)]
async fn known_keys_outlast_a_database_outage_that_is_reported_once(app: Application) -> laravel::Result<()> {
    let (_, connection) = connection_to("production").await?;
    let reports = laravel::resolve::<Reports>().await?;
    app.tick(WATCH).await?;
    app.get(endpoint(&connection)).await.assert_ok();

    for outages in 1..=2 {
        let outage = testing::take_the_database_down();
        app.tick(WATCH).await?;
        app.tick(WATCH).await?;
        app.get(endpoint(&connection)).await.assert_ok();
        assert_eq!(reports.0.lock().expect("no test panicked").len(), outages);

        drop(outage);
        app.tick(WATCH).await?;
    }

    Ok(())
}

#[laravel::test(app = keeping_reports)]
async fn a_payload_outlasts_failed_builds_that_are_reported_once(app: Application) -> laravel::Result<()> {
    let (_, connection) = connection_to("production").await?;
    let reports = laravel::resolve::<Reports>().await?;
    app.tick(WATCH).await?;

    for outages in 1..=2 {
        sdk_payloads::bump().await?;
        let outage = testing::take_the_database_down();
        app.tick(WATCH).await?;
        app.tick(WATCH).await?;
        // The keys couldn't be read either, and that's a report of its own.
        assert_eq!(reports.0.lock().expect("no test panicked").len(), 2 * outages);
        app.get(endpoint(&connection)).await.assert_ok();

        drop(outage);
        app.tick(WATCH).await?;
    }

    Ok(())
}

#[laravel::test]
async fn a_deleted_connections_key_is_gone_at_once(app: Application) -> laravel::Result<()> {
    let (_, connection) = connection_to("production").await?;
    app.tick(WATCH).await?;
    app.get(endpoint(&connection)).await.assert_ok();

    connection.clone().delete().await?;

    app.get(endpoint(&connection)).await.assert_not_found();

    Ok(())
}

/// The payload an app gets once the server has looked for changes.
async fn payload(app: &Application, connection: &SdkConnection) -> laravel::Result<Payload> {
    app.tick(WATCH).await?;

    Ok(serde_json::from_str(&app.get(endpoint(connection)).await.text())?)
}

/// What the SDK sends once a stream has told it of a change.
fn refresh(app: &Application, connection: &SdkConnection) -> TestRequest {
    app.get(endpoint(connection)).header("cache-control", "max-age=0")
}

/// `checkout` on in `production`, read through a connection to `production`.
async fn checkout_in_production() -> laravel::Result<(SdkConnection, Flag, FlagEnvironment)> {
    let (production, connection) = connection_to("production").await?;
    let flag = create!(Flag::factory() { key: "checkout" }).await?;
    let row = create!(FlagEnvironment {
        flag: &flag,
        environment: &production,
        enabled: true,
    })
    .await?;

    Ok((connection, flag, row))
}

fn rule_ids(payload: &Payload) -> Vec<u64> {
    payload.features["checkout"].rules.iter().map(|rule| rule.id).collect()
}

#[laravel::test]
async fn turning_a_flag_on_waits_in_its_draft(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (_, connection) = connection_to("production").await?;
    create!(Flag::factory() { key: "checkout" }).await?;
    assert!(!payload(&app, &connection).await?.features["checkout"].enabled);
    let version = sdk_payloads::version().await?;

    app.put("/flags/checkout/environments/production")
        .acting_as(&user)
        .json(json!({ "enabled": true }))
        .await
        .assert_redirect_to("/flags/checkout");

    assert!(!payload(&app, &connection).await?.features["checkout"].enabled);
    assert_eq!(sdk_payloads::version().await?, version);

    Ok(())
}

#[laravel::test]
async fn creating_editing_and_deleting_a_flag_shows_up(app: Application) -> laravel::Result<()> {
    let (production, connection) = connection_to("production").await?;
    assert!(payload(&app, &connection).await?.features.is_empty());

    let mut flag = create!(Flag::factory() {
        key: "checkout",
        default_value: json!(false),
    })
    .await?;
    assert!(!payload(&app, &connection).await?.features["checkout"].enabled);

    create!(FlagEnvironment {
        flag: &flag,
        environment: &production,
        enabled: true,
    })
    .await?;
    assert_eq!(
        payload(&app, &connection).await?.features["checkout"].default_value,
        Some(json!(false))
    );

    update!(flag {
        default_value: json!(true)
    })
    .await?;
    assert_eq!(
        payload(&app, &connection).await?.features["checkout"].default_value,
        Some(json!(true))
    );

    flag.delete().await?;
    assert!(payload(&app, &connection).await?.features.is_empty());

    Ok(())
}

#[laravel::test]
async fn adding_editing_and_deleting_a_rule_shows_up(app: Application) -> laravel::Result<()> {
    let (connection, _, row) = checkout_in_production().await?;
    assert!(rule_ids(&payload(&app, &connection).await?).is_empty());

    let mut rule = create!(TargetingRule::factory() {
        flag_environment: &row,
        value: json!(true),
    })
    .await?;
    let served = payload(&app, &connection).await?;
    assert_eq!(rule_ids(&served), [rule.id]);
    assert_eq!(served.features["checkout"].rules[0].value, json!(true));

    update!(rule { value: json!(false) }).await?;
    assert_eq!(
        payload(&app, &connection).await?.features["checkout"].rules[0].value,
        json!(false)
    );

    rule.delete().await?;
    assert!(rule_ids(&payload(&app, &connection).await?).is_empty());

    Ok(())
}

#[laravel::test]
async fn moving_a_rule_waits_in_the_draft(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (connection, _, row) = checkout_in_production().await?;
    let first = create!(TargetingRule::factory() { flag_environment: &row, position: 1 }).await?;
    let second = create!(TargetingRule::factory() { flag_environment: &row, position: 2 }).await?;
    assert_eq!(rule_ids(&payload(&app, &connection).await?), [first.id, second.id]);

    app.put(format!(
        "/flags/checkout/environments/production/rules/{}/position",
        second.id
    ))
    .acting_as(&user)
    .json(json!({ "direction": "up" }))
    .await
    .assert_redirect_to("/flags/checkout");

    assert_eq!(rule_ids(&payload(&app, &connection).await?), [first.id, second.id]);

    Ok(())
}

#[laravel::test]
async fn changing_a_rollout_waits_in_the_draft(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (connection, _, row) = checkout_in_production().await?;
    let rule = create!(TargetingRule::factory().rollout(25) { flag_environment: &row }).await?;
    let percentage = |payload: Payload| {
        payload.features["checkout"].rules[0]
            .rollout
            .as_ref()
            .map(|rollout| rollout.percentage)
    };
    assert_eq!(percentage(payload(&app, &connection).await?), Some(25));
    let version = sdk_payloads::version().await?;

    app.put(format!(
        "/flags/checkout/environments/production/rules/{}/rollout",
        rule.id
    ))
    .acting_as(&user)
    .json(json!({ "rollout_percentage": "40" }))
    .await
    .assert_redirect_to("/flags/checkout");

    assert_eq!(percentage(payload(&app, &connection).await?), Some(25));
    assert_eq!(
        sdk_payloads::version().await?,
        version,
        "the draft's rule changed, not the live one"
    );

    Ok(())
}

#[laravel::test]
async fn editing_an_environment_shows_up(app: Application) -> laravel::Result<()> {
    let (mut production, connection) = connection_to("production").await?;
    assert_eq!(payload(&app, &connection).await?.environment, "production");

    update!(production { key: "prod" }).await?;

    assert_eq!(payload(&app, &connection).await?.environment, "prod");

    Ok(())
}

#[laravel::test]
async fn deleting_an_environment_bumps_the_version_and_stops_its_keys(app: Application) -> laravel::Result<()> {
    let (staging, connection) = connection_to("staging").await?;
    app.tick(WATCH).await?;
    app.get(endpoint(&connection)).await.assert_ok();
    let before = sdk_payloads::version().await?;

    staging.delete().await?;

    assert_eq!(sdk_payloads::version().await?, before + 1);
    app.get(endpoint(&connection)).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn sdk_connections_leave_the_version_alone(_app: Application) -> laravel::Result<()> {
    let production = create!(Environment::factory() { key: "production" }).await?;
    let version = sdk_payloads::version().await?;

    let mut connection = create!(SdkConnection::factory() { environment: &production }).await?;
    update!(connection { name: "Renamed" }).await?;
    connection.delete().await?;

    assert_eq!(sdk_payloads::version().await?, version);

    Ok(())
}

fn flag_keys(payload: Payload) -> Vec<String> {
    payload.features.into_keys().collect()
}

#[laravel::test]
async fn a_scoped_connection_serves_only_its_projects_flags(app: Application) -> laravel::Result<()> {
    let (production, everything) = connection_to("production").await?;
    let checkout = create!(Project::factory() { key: "checkout" }).await?;
    let search = create!(Project::factory() { key: "search" }).await?;
    let scoped = create!(SdkConnection::factory() {
        environment: &production,
        project_id: Some(checkout.id),
    })
    .await?;
    create!(Flag::factory() { key: "checkout-redesign", project_id: Some(checkout.id) }).await?;
    create!(Flag::factory() { key: "fuzzy-search", project_id: Some(search.id) }).await?;
    create!(Flag::factory() { key: "max-upload-mb" }).await?;

    // Scoped first, so a payload kept for both would hand the unscoped app the smaller one.
    assert_eq!(flag_keys(payload(&app, &scoped).await?), ["checkout-redesign"]);
    assert_eq!(
        flag_keys(payload(&app, &everything).await?),
        ["checkout-redesign", "fuzzy-search", "max-upload-mb"]
    );

    Ok(())
}

#[laravel::test]
async fn moving_a_flag_between_projects_shows_up(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (production, _) = connection_to("production").await?;
    let checkout = create!(Project::factory() { key: "checkout" }).await?;
    let search = create!(Project::factory() { key: "search" }).await?;
    let scoped = create!(SdkConnection::factory() {
        environment: &production,
        project_id: Some(checkout.id),
    })
    .await?;
    create!(Flag::factory() { key: "checkout-redesign", project_id: Some(checkout.id) }).await?;
    assert_eq!(flag_keys(payload(&app, &scoped).await?), ["checkout-redesign"]);

    for (project, expected) in [
        (search.id.to_string(), vec![]),
        (checkout.id.to_string(), vec!["checkout-redesign"]),
    ] {
        app.put("/flags/checkout-redesign")
            .acting_as(&user)
            .form([("default_value", "false"), ("project_id", project.as_str())])
            .await
            .assert_redirect_to("/flags/checkout-redesign");

        assert_eq!(flag_keys(payload(&app, &scoped).await?), expected);
    }

    Ok(())
}

#[laravel::test]
async fn revisions_leave_the_seeded_payload_as_it_was(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;
    let connection = SdkConnection::query().first_or_fail().await?;
    let rules = TargetingRule::query().order_by(TargetingRule::id.asc()).get().await?;

    // The development payload as served before flags had revisions, with this database's rule ids. Off flags have
    // since stopped sending their defaults, rules an empty rollout, and the groups got a version.
    app.get(endpoint(&connection))
        .await
        .assert_ok()
        .assert_exact_json(json!({
            "environment": "development",
            "features": {
                "checkout-redesign": {
                    "key": "checkout-redesign",
                    "enabled": true,
                    "default_value": false,
                    "rules": [
                        {
                            "id": rules[0].id,
                            "conditions": [{ "attribute": "country", "operator": "in", "values": ["BR", "PT"] }],
                            "value": true,
                        },
                        {
                            "id": rules[1].id,
                            "conditions": [],
                            "rollout": { "percentage": 50, "hash_attribute": "id" },
                            "value": true,
                        },
                    ],
                },
                "max-upload-mb": { "key": "max-upload-mb", "enabled": false, "rules": [] },
                "pricing-config": { "key": "pricing-config", "enabled": false, "rules": [] },
                "welcome-message": { "key": "welcome-message", "enabled": false, "rules": [] },
            },
            "groups_version": "44136fa355b3678a1146ad16f7e8649e",
            "saved_groups": {},
        }));

    Ok(())
}

async fn id_group(key: &str, ids: &[&str]) -> laravel::Result<SavedGroup> {
    let ids = Json(ids.iter().map(|&id| id.to_owned()).collect::<Vec<_>>());

    create!(SavedGroup::factory() { key, ids }).await
}

fn naming(operator: Operator, group: &str) -> Json<Vec<Condition>> {
    Json(vec![Condition::new("id", operator, &[group])])
}

#[laravel::test]
async fn a_payload_carries_the_groups_its_live_rules_use(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (connection, flag, row) = checkout_in_production().await?;
    let production = Environment::find_or_fail(row.environment_id).await?;
    id_group("beta-testers", &["u_3", "u_1", "u_2"]).await?;
    create!(SavedGroup::factory().conditions() { key: "internal-staff" }).await?;
    for key in ["draft-only", "off-flag", "staging-only", "unused"] {
        id_group(key, &["u_1"]).await?;
    }

    // Live in an on flag.
    let in_group = naming(Operator::InGroup, "beta-testers");
    create!(TargetingRule::factory() { flag_environment: &row, conditions: in_group }).await?;
    let matches_group = naming(Operator::MatchesGroup, "internal-staff");
    create!(TargetingRule::factory() { flag_environment: &row, conditions: matches_group }).await?;
    // Only in the flag's draft.
    let draft = revisions::draft(&Flag::find_or_fail(flag.id).await?, &user).await?;
    let draft_row = FlagEnvironment::query()
        .filter(FlagEnvironment::flag_revision_id.eq(draft.id) & FlagEnvironment::environment_id.eq(production.id))
        .first_or_fail()
        .await?;
    let draft_only = naming(Operator::NotInGroup, "draft-only");
    create!(TargetingRule::factory() { flag_environment: &draft_row, conditions: draft_only }).await?;
    // In a flag that's off here, and in another environment.
    let banner = create!(Flag::factory() { key: "banner" }).await?;
    let off = create!(FlagEnvironment {
        flag: &banner,
        environment: &production,
        enabled: false
    })
    .await?;
    let off_flag = naming(Operator::InGroup, "off-flag");
    create!(TargetingRule::factory() { flag_environment: &off, conditions: off_flag }).await?;
    let staging = create!(Environment::factory() { key: "staging" }).await?;
    let in_staging = create!(FlagEnvironment {
        flag: &banner,
        environment: &staging,
        enabled: true
    })
    .await?;
    let staging_only = naming(Operator::InGroup, "staging-only");
    create!(TargetingRule::factory() { flag_environment: &in_staging, conditions: staging_only }).await?;

    let payload = payload(&app, &connection).await?;

    assert_eq!(
        serde_json::to_value(&payload.saved_groups)?,
        json!({
            "beta-testers": { "ids": ["u_1", "u_2", "u_3"] },
            "internal-staff": {
                "conditions": [{ "attribute": "email", "operator": "contains", "values": ["@example.com"] }],
            },
        })
    );

    Ok(())
}

#[laravel::test]
async fn a_scoped_payload_carries_only_its_projects_groups(app: Application) -> laravel::Result<()> {
    let production = create!(Environment::factory() { key: "production" }).await?;
    let checkout = create!(Project::factory() { key: "checkout" }).await?;
    let scoped = create!(SdkConnection::factory() {
        environment: &production,
        project_id: Some(checkout.id),
    })
    .await?;
    for (key, project_id, group) in [
        ("checkout-redesign", Some(checkout.id), "beta-testers"),
        ("max-upload-mb", None, "other-testers"),
    ] {
        id_group(group, &["u_1"]).await?;
        let flag = create!(Flag::factory() { key, project_id }).await?;
        let row = create!(FlagEnvironment {
            flag: &flag,
            environment: &production,
            enabled: true
        })
        .await?;
        create!(TargetingRule::factory() { flag_environment: &row, conditions: naming(Operator::InGroup, group) })
            .await?;
    }

    let groups: Vec<String> = payload(&app, &scoped).await?.saved_groups.into_keys().collect();

    assert_eq!(groups, ["beta-testers"]);

    Ok(())
}

#[laravel::test]
async fn editing_a_groups_ids_changes_the_next_payload(app: Application) -> laravel::Result<()> {
    let (connection, _, row) = checkout_in_production().await?;
    let mut testers = id_group("beta-testers", &["u_1"]).await?;
    let conditions = naming(Operator::InGroup, "beta-testers");
    create!(TargetingRule::factory() { flag_environment: &row, conditions }).await?;
    let ana: Map<String, Value> = serde_json::from_value(json!({ "id": "u_9" }))?;
    let served = |payload: &Payload| evaluate(&payload.features["checkout"], &ana, &payload.saved_groups).reason;

    assert_eq!(served(&payload(&app, &connection).await?), Reason::Default);
    let before = sdk_payloads::version().await?;

    update!(testers {
        ids: Json(vec!["u_1".to_owned(), "u_9".to_owned()])
    })
    .await?;

    assert_eq!(sdk_payloads::version().await?, before + 1);
    let payload = payload(&app, &connection).await?;
    assert!(matches!(served(&payload), Reason::Rule { .. }));

    Ok(())
}

/// `checkout` on in `production`, for the users in `beta-testers`.
async fn checkout_for_testers() -> laravel::Result<(SdkConnection, Flag, SavedGroup)> {
    let (connection, flag, row) = checkout_in_production().await?;
    let testers = id_group("beta-testers", &["u_1", "u_2"]).await?;
    let conditions = naming(Operator::InGroup, "beta-testers");
    create!(TargetingRule::factory() { flag_environment: &row, conditions }).await?;

    Ok((connection, flag, testers))
}

/// A read by an app that has the groups of this version.
fn holding(app: &Application, connection: &SdkConnection, groups_version: &str) -> TestRequest {
    app.get(format!("{}?groups={groups_version}", endpoint(connection)))
}

#[laravel::test]
async fn an_app_that_has_the_groups_gets_only_the_flags(app: Application) -> laravel::Result<()> {
    let (connection, ..) = checkout_for_testers().await?;
    let full = app.get(endpoint(&connection)).await;
    let etag = full.header("etag").expect("an etag");
    let mut expected = full.json();
    let version = expected["groups_version"].as_str().expect("a version").to_owned();

    let plain = holding(&app, &connection, &version).await;
    let compressed = holding(&app, &connection, &version)
        .header("accept-encoding", "gzip")
        .await;
    let unchanged = holding(&app, &connection, &version).header("if-none-match", etag).await;

    expected.as_object_mut().expect("an object").remove("saved_groups");
    assert_eq!(plain.assert_ok().json(), expected);
    let mut unpacked = String::new();
    GzDecoder::new(&compressed.assert_ok().bytes()[..]).read_to_string(&mut unpacked)?;
    assert_eq!(unpacked, plain.text());
    unchanged.assert_not_modified();
    for response in [&plain, &compressed, &unchanged] {
        response.assert_header("etag", etag);
    }

    Ok(())
}

#[laravel::test]
async fn any_other_groups_version_gets_the_groups_too(app: Application) -> laravel::Result<()> {
    let (connection, ..) = checkout_for_testers().await?;
    let full = app.get(endpoint(&connection)).await;

    for held in ["", "older", "%00", "a&groups=b"] {
        let response = holding(&app, &connection, held).await;

        assert_eq!(response.assert_ok().text(), full.text(), "{held}");
    }

    Ok(())
}

#[laravel::test]
async fn only_a_change_to_a_group_sends_the_groups_again(app: Application) -> laravel::Result<()> {
    let (connection, mut flag, mut testers) = checkout_for_testers().await?;
    let held = payload(&app, &connection).await?.groups_version;

    update!(flag {
        default_value: json!(true)
    })
    .await?;
    app.tick(WATCH).await?;
    holding(&app, &connection, &held)
        .await
        .assert_json_path("features.checkout.default_value", true)
        .assert_json_path("groups_version", held.as_str())
        .assert_json_missing_path("saved_groups");

    update!(testers {
        ids: Json(vec!["u_9".to_owned()])
    })
    .await?;
    app.tick(WATCH).await?;
    let response = holding(&app, &connection, &held).await;
    response
        .assert_json_path("features.checkout.default_value", true)
        .assert_json_path("saved_groups.beta-testers.ids", json!(["u_9"]));
    assert_ne!(response.json()["groups_version"], held.as_str());

    Ok(())
}

/// Missing groups would mean that the app keeps those it has.
#[laravel::test]
async fn a_payload_that_uses_no_group_sends_empty_groups(app: Application) -> laravel::Result<()> {
    let (connection, _, testers) = checkout_for_testers().await?;
    let held = payload(&app, &connection).await?.groups_version;

    testers.delete().await?;
    app.tick(WATCH).await?;

    holding(&app, &connection, &held)
        .await
        .assert_json_path("saved_groups", json!({}));

    Ok(())
}

#[laravel::test]
async fn creating_and_deleting_a_group_bump_the_version(_app: Application) -> laravel::Result<()> {
    let before = sdk_payloads::version().await?;

    // A rule may name the key before the group exists.
    let testers = id_group("beta-testers", &["u_1"]).await?;
    assert_eq!(sdk_payloads::version().await?, before + 1);

    testers.delete().await?;
    assert_eq!(sdk_payloads::version().await?, before + 2);

    Ok(())
}

fn at(time: &str) -> Timestamp {
    time.parse().expect("a valid time")
}

#[laravel::test]
async fn each_request_counts_against_its_connection_by_the_hour(app: Application) -> laravel::Result<()> {
    app.travel_to(at("2026-12-17T14:25:00Z"));
    let (_, connection) = connection_to("production").await?;
    create!(Flag::factory() { key: "checkout" }).await?;

    let first = app.get(endpoint(&connection)).await;
    let etag = first.header("etag").expect("an etag").to_owned();
    app.get(endpoint(&connection))
        .header("if-none-match", &etag)
        .await
        .assert_status(304);
    app.tick("flush-reader-usage").await?;
    // A later flush adds to the hour's row rather than replacing it...
    app.get(endpoint(&connection)).await.assert_ok();
    app.tick("flush-reader-usage").await?;

    let usage = ReaderUsage::query().get().await?;
    assert_eq!(usage.len(), 1);
    assert_eq!(usage[0].sdk_connection_id, Some(connection.id));
    assert_eq!(usage[0].api_key_id, None);
    assert_eq!(usage[0].hour, at("2026-12-17T14:00:00Z"));
    assert_eq!((usage[0].requests, usage[0].unchanged), (3, 1));
    let connection = SdkConnection::find_or_fail(connection.id).await?;
    assert_eq!(connection.last_used_at, Some(at("2026-12-17T14:25:00Z")));

    Ok(())
}

/// The connection's counts are written before the key's. This fails in between, so keeping the first half would count it
/// twice.
#[laravel::test]
async fn a_failed_flush_leaves_every_count_to_the_next(app: Application) -> laravel::Result<()> {
    app.travel_to(at("2026-12-17T14:25:00Z"));
    let (production, connection) = connection_to("production").await?;
    let (key, secret) = ApiKey::issue(&production, None, "Checkout service").await?;
    let read = async || {
        app.get(endpoint(&connection)).await.assert_ok();
        app.post("/api/evaluations")
            .token(&secret)
            .json(json!({}))
            .await
            .assert_ok();
    };
    read().await;

    let failing = testing::fail_queries(|sql| sql.contains(r#"conflict ("api_key_id", "hour")"#));
    assert!(app.tick("flush-reader-usage").await.is_err());
    app.travel(5.minutes());
    read().await;
    assert!(app.tick("flush-reader-usage").await.is_err());
    drop(failing);
    for _ in 0..2 {
        app.tick("flush-reader-usage").await?;
    }

    let requests = ReaderUsage::query().pluck(ReaderUsage::requests).await?;
    assert_eq!(requests, [2, 2]);
    let last_used = [
        SdkConnection::find_or_fail(connection.id).await?.last_used_at,
        ApiKey::find_or_fail(key.id).await?.last_used_at,
    ];
    assert_eq!(last_used, [Some(at("2026-12-17T14:30:00Z")); 2]);

    Ok(())
}

#[laravel::test]
async fn last_used_never_moves_back(app: Application) -> laravel::Result<()> {
    app.travel_to(at("2026-12-17T14:25:00Z"));
    let (_, connection) = connection_to("production").await?;
    let later = at("2026-12-17T15:00:00Z");
    // As another process's flush would leave it...
    db::table("sdk_connections")
        .filter(db::col("id").eq(connection.id))
        .update(db::values! { last_used_at: later })
        .await?;

    app.get(endpoint(&connection)).await.assert_ok();
    app.tick("flush-reader-usage").await?;

    let connection = SdkConnection::find_or_fail(connection.id).await?;
    assert_eq!(connection.last_used_at, Some(later));

    Ok(())
}

#[laravel::test]
async fn an_unknown_key_counts_nothing(app: Application) -> laravel::Result<()> {
    app.get("/api/sdk/sdk-0000000000000000").await.assert_not_found();
    app.tick("flush-reader-usage").await?;

    assert_eq!(ReaderUsage::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn usage_older_than_30_days_is_pruned(app: Application) -> laravel::Result<()> {
    app.travel_to(at("2026-12-17T14:25:00Z"));
    let (_, connection) = connection_to("production").await?;
    for hour in ["2026-11-17T13:00:00Z", "2026-11-17T15:00:00Z"] {
        create!(ReaderUsage::factory() { sdk_connection: &connection, hour: at(hour) }).await?;
    }

    reader_usage::prune().await?;

    let hours = ReaderUsage::query().pluck(ReaderUsage::hour).await?;
    assert_eq!(hours, [at("2026-11-17T15:00:00Z")]);

    Ok(())
}
