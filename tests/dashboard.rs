use app::actions::revisions;
use app::models::{
    ApiKey, Environment, Flag, FlagEnvironment, FlagRevision, Project, ReaderUsage, SdkConnection, TargetingRule, User,
    Webhook, WebhookDelivery,
};
use laravel::db;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde_json::{Value, json};

async fn admin() -> laravel::Result<User> {
    create!(User::factory() {
        email: "admin@example.com",
        password: "correct-horse",
    })
    .await
}

#[laravel::test]
async fn a_guest_is_sent_from_home_to_sign_in(app: Application) {
    app.get("/").await.assert_redirect_to("/login").assert_guest();
}

#[laravel::test]
async fn a_guest_is_sent_from_the_dashboard_to_sign_in(app: Application) {
    app.get("/dashboard").await.assert_redirect_to("/login").assert_guest();
}

#[laravel::test]
async fn home_goes_to_the_dashboard(app: Application) -> laravel::Result<()> {
    let user = admin().await?;

    app.get("/").acting_as(&user).await.assert_redirect_to("/dashboard");

    Ok(())
}

#[laravel::test]
async fn the_dashboard_renders(app: Application) -> laravel::Result<()> {
    let user = admin().await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dashboard");

    Ok(())
}

#[laravel::test]
async fn pages_encrypt_their_history(app: Application) -> laravel::Result<()> {
    let user = admin().await?;

    let dashboard = app.get("/dashboard").acting_as(&user).await;

    assert!(dashboard.assert_inertia().page().encrypt_history);

    Ok(())
}

#[laravel::test]
async fn signing_out_clears_the_history(app: Application) -> laravel::Result<()> {
    let user = admin().await?;

    let before = app.get("/login").await;
    assert!(!before.assert_inertia().page().clear_history);

    let signed_out = app.post("/logout").acting_as(&user).await;
    signed_out.assert_redirect_to("/login");

    let after = app.get("/login").with_cookies_from(&signed_out).await;
    assert!(after.assert_inertia().page().clear_history);

    Ok(())
}

#[laravel::test]
async fn signing_in_returns_to_the_page_asked_for(app: Application) -> laravel::Result<()> {
    let user = admin().await?;

    let visit = app.get("/").await;
    visit.assert_redirect_to("/login");

    app.post("/login")
        .with_cookies_from(&visit)
        .form([("email", "admin@example.com"), ("password", "correct-horse")])
        .await
        .assert_redirect_to("/")
        .assert_authenticated_as(&user);

    Ok(())
}

/// `development`, then `production`, the protected one, then `staging`, in id order.
async fn environments() -> laravel::Result<[Environment; 3]> {
    Ok([
        create!(Environment::factory() { key: "development" }).await?,
        create!(Environment::factory().protected() { key: "production" }).await?,
        create!(Environment::factory() { key: "staging" }).await?,
    ])
}

async fn turn_on(flag: &Flag, environment: &Environment) -> laravel::Result<FlagEnvironment> {
    create!(FlagEnvironment::factory() { flag: flag, environment: environment }).await
}

async fn add_rule(row: &FlagEnvironment, position: i32, rollout: Option<i32>) -> laravel::Result<TargetingRule> {
    match rollout {
        Some(percentage) => {
            create!(TargetingRule::factory().rollout(percentage) { flag_environment: row, position: position }).await
        }
        None => create!(TargetingRule::factory() { flag_environment: row, position: position }).await,
    }
}

async fn dashboard(app: &Application, user: &User, query: &str) -> Value {
    let props = app
        .get(format!("/dashboard{query}"))
        .acting_as(user)
        .await
        .assert_inertia()
        .page()
        .props
        .clone();

    Value::Object(props)
}

fn flag_row<'a>(props: &'a Value, key: &str) -> &'a Value {
    props["flags"]["data"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|row| row["key"] == key)
        .unwrap_or_else(|| panic!("no row for {key}"))
}

#[laravel::test]
async fn the_dashboard_opens_the_first_protected_environment(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    environments().await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Dashboard")
        .equals("environment", "production")
        .has_count("environments", 3)
        .equals("environments.0.key", "development")
        .equals("environments.1.protected", true);

    Ok(())
}

#[laravel::test]
async fn with_none_protected_the_dashboard_opens_the_first(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    create!(Environment::factory() { key: "staging" }).await?;
    create!(Environment::factory() { key: "development" }).await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("environment", "staging");

    Ok(())
}

#[laravel::test]
async fn each_card_opens_its_own_environment(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    environments().await?;

    app.get("/dashboard?environment=staging")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("environment", "staging")
        .equals("filter.environment", "staging");
    app.get("/dashboard?environment=deleted")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("environment", "production");

    Ok(())
}

#[laravel::test]
async fn without_environments_there_is_nothing_to_show(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    Flag::factory().create().await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("environments", 0)
        .equals("environment", Value::Null)
        .equals("flags", Value::Null)
        .equals("total_flags", 1);

    Ok(())
}

#[laravel::test]
async fn each_environment_counts_its_flags_on(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let [development, production, _] = environments().await?;
    let checkout = Flag::factory().create().await?;
    turn_on(&checkout, &development).await?;
    let row = turn_on(&checkout, &production).await?;
    add_rule(&row, 1, Some(10)).await?;
    let search = Flag::factory().create().await?;
    turn_on(&search, &development).await?;
    Flag::factory().create().await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("total_flags", 3)
        .equals("environments.0.flags_on", 2)
        .equals("environments.0.partial", 0)
        .equals("environments.1.flags_on", 1)
        .equals("environments.1.partial", 1)
        .equals("environments.2.flags_on", 0);

    Ok(())
}

#[laravel::test]
async fn the_state_says_what_the_environment_serves(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let [_, production, _] = environments().await?;
    create!(Flag::factory() { key: "no-row" }).await?;
    let switched_off = create!(Flag::factory() { key: "switched-off" }).await?;
    create!(FlagEnvironment::factory() { flag: &switched_off, environment: &production, enabled: false }).await?;
    let for_everyone = create!(Flag::factory() { key: "for-everyone" }).await?;
    turn_on(&for_everyone, &production).await?;
    let two_rules = create!(Flag::factory() { key: "two-rules" }).await?;
    let row = turn_on(&two_rules, &production).await?;
    add_rule(&row, 1, None).await?;
    add_rule(&row, 2, Some(100)).await?;
    let one_rollout = create!(Flag::factory() { key: "one-rollout" }).await?;
    let row = turn_on(&one_rollout, &production).await?;
    add_rule(&row, 1, None).await?;
    add_rule(&row, 2, Some(25)).await?;
    let two_rollouts = create!(Flag::factory() { key: "two-rollouts" }).await?;
    let row = turn_on(&two_rollouts, &production).await?;
    add_rule(&row, 2, Some(50)).await?;
    add_rule(&row, 1, Some(10)).await?;

    let props = dashboard(&app, &user, "").await;

    assert_eq!(flag_row(&props, "no-row")["state"], json!({ "kind": "off" }));
    assert_eq!(flag_row(&props, "switched-off")["state"], json!({ "kind": "off" }));
    assert_eq!(flag_row(&props, "for-everyone")["state"], json!({ "kind": "default" }));
    assert_eq!(
        flag_row(&props, "two-rules")["state"],
        json!({ "kind": "rules", "count": 2 })
    );
    assert_eq!(
        flag_row(&props, "one-rollout")["state"],
        json!({ "kind": "rollout", "percent": 25, "count": 1 })
    );
    assert_eq!(
        flag_row(&props, "two-rollouts")["state"],
        json!({ "kind": "rollout", "percent": 10, "count": 2 })
    );

    Ok(())
}

#[laravel::test]
async fn elsewhere_groups_the_environments_that_read_differently(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let [development, production, staging] = environments().await?;
    let same = create!(Flag::factory() { key: "same" }).await?;
    turn_on(&same, &development).await?;
    turn_on(&same, &production).await?;
    // Environments have different rules on purpose, so rules aren't drift...
    let row = turn_on(&same, &staging).await?;
    add_rule(&row, 1, None).await?;
    let production_only = create!(Flag::factory() { key: "production-only" }).await?;
    turn_on(&production_only, &production).await?;
    let mixed = create!(Flag::factory() { key: "mixed" }).await?;
    turn_on(&mixed, &production).await?;
    let row = turn_on(&mixed, &staging).await?;
    add_rule(&row, 1, Some(10)).await?;

    let props = dashboard(&app, &user, "").await;

    assert_eq!(flag_row(&props, "same")["elsewhere"], json!([]));
    assert_eq!(
        flag_row(&props, "production-only")["elsewhere"],
        json!([{ "reach": { "kind": "off" }, "environments": ["development", "staging"] }])
    );
    assert_eq!(
        flag_row(&props, "mixed")["elsewhere"],
        json!([
            { "reach": { "kind": "off" }, "environments": ["development"] },
            { "reach": { "kind": "percent", "percent": 10 }, "environments": ["staging"] },
        ])
    );

    Ok(())
}

#[laravel::test]
async fn only_flags_that_differ_pages_on_the_server(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let [development, production, staging] = environments().await?;
    for flag in Flag::factory().count(55).create().await? {
        turn_on(&flag, &production).await?;
    }
    for flag in Flag::factory().count(5).create().await? {
        for environment in [&development, &production, &staging] {
            turn_on(&flag, environment).await?;
        }
    }

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("flags.data", 50)
        .equals("flags.total", 60);
    app.get("/dashboard?environment=production&differs=1")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("filter.differs", "1")
        .equals("flags.total", 55)
        .equals("flags.last_page", 2);
    let page = dashboard(&app, &user, "?environment=production&differs=1&page=2").await;

    assert_eq!(page["flags"]["data"].as_array().map(Vec::len), Some(5));
    let previous = page["flags"]["prev_page_url"].as_str().unwrap_or_default();
    assert!(
        previous.contains("differs=1") && previous.contains("environment=production"),
        "{previous}"
    );

    Ok(())
}

#[laravel::test]
async fn a_draft_shows_as_a_mark_and_changes_no_state(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let [_, production, _] = environments().await?;
    let checkout = create!(Flag::factory() { key: "checkout" }).await?;
    turn_on(&checkout, &production).await?;
    create!(Flag::factory() { key: "untouched" }).await?;
    let draft = revisions::draft(&Flag::find_or_fail(checkout.id).await?, &user).await?;
    let mut row = draft.flag_environments().first_or_fail().await?;
    update!(row { enabled: false }).await?;

    let props = dashboard(&app, &user, "").await;

    assert_eq!(flag_row(&props, "checkout")["draft_open"], true);
    assert_eq!(flag_row(&props, "checkout")["state"], json!({ "kind": "default" }));
    assert_eq!(flag_row(&props, "untouched")["draft_open"], false);

    Ok(())
}

#[laravel::test]
async fn every_role_sees_the_flags(app: Application) -> laravel::Result<()> {
    let viewer = User::factory().viewer().create().await?;
    let [_, production, _] = environments().await?;
    let checkout = create!(Flag::factory() { key: "checkout" }).await?;
    turn_on(&checkout, &production).await?;

    app.get("/dashboard")
        .acting_as(&viewer)
        .await
        .assert_inertia()
        .equals("flags.data.0.key", "checkout")
        .equals("environments.1.flags_on", 1);

    Ok(())
}

/// Opens `flag`'s draft as `user` and returns its row in `environment`.
async fn draft_row(
    flag: &Flag,
    user: &User,
    environment: &Environment,
) -> laravel::Result<(FlagRevision, FlagEnvironment)> {
    let draft = revisions::draft(&Flag::find_or_fail(flag.id).await?, user).await?;
    let row = draft
        .flag_environments()
        .filter(FlagEnvironment::environment_id.eq(environment.id))
        .first_or_fail()
        .await?;

    Ok((draft, row))
}

#[laravel::test]
async fn open_drafts_count_only_where_a_draft_reaches(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let [development, production, staging] = environments().await?;
    let banner = create!(Flag::factory() { key: "banner" }).await?;
    turn_on(&banner, &production).await?;
    turn_on(&banner, &staging).await?;
    let (_, row) = draft_row(&banner, &user, &staging).await?;
    add_rule(&row, 1, None).await?;
    // A new default value reaches every environment where the flag is on...
    let limit = create!(Flag::factory().number() { key: "limit" }).await?;
    turn_on(&limit, &development).await?;
    turn_on(&limit, &production).await?;
    let mut draft = revisions::draft(&Flag::find_or_fail(limit.id).await?, &user).await?;
    update!(draft {
        default_value: json!(500)
    })
    .await?;

    let production = dashboard(&app, &user, "").await;
    let staging = dashboard(&app, &user, "?environment=staging").await;
    let development = dashboard(&app, &user, "?environment=development").await;

    assert_eq!(production["tiles"]["drafts"]["count"], 1);
    assert_eq!(production["tiles"]["drafts"]["first"][0]["flag"], "limit");
    assert_eq!(production["tiles"]["drafts"]["first"][0]["by"], user.name.as_str());
    assert_eq!(staging["tiles"]["drafts"]["count"], 1);
    assert_eq!(staging["tiles"]["drafts"]["first"][0]["flag"], "banner");
    assert_eq!(development["tiles"]["drafts"]["count"], 1);
    assert_eq!(development["tiles"]["drafts"]["first"][0]["flag"], "limit");

    Ok(())
}

#[laravel::test]
async fn who_reads_it_lists_the_environment_connections_then_keys(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let [_, production, staging] = environments().await?;
    let checkout = create!(Project::factory() { name: "Checkout" }).await?;
    create!(SdkConnection::factory() { name: "Web app", environment: &production }).await?;
    create!(SdkConnection::factory() { name: "Android app", environment: &production, project: &checkout }).await?;
    create!(SdkConnection::factory() { name: "Staging app", environment: &staging }).await?;
    create!(ApiKey::factory() { name: "Billing service", environment: &production }).await?;

    let props = dashboard(&app, &user, "").await;
    let readers = props["readers"].as_array().cloned().unwrap_or_default();

    let names: Vec<&str> = readers.iter().filter_map(|reader| reader["name"].as_str()).collect();
    assert_eq!(names, ["Android app", "Web app", "Billing service"]);
    assert_eq!(readers[0]["kind"], "sdk_connection");
    assert_eq!(readers[0]["project"]["name"], "Checkout");
    assert_eq!(readers[1]["project"], Value::Null);
    assert_eq!(readers[2]["kind"], "api_key");
    assert!(readers[2]["prefix"].as_str().is_some_and(|prefix| !prefix.is_empty()));
    assert!(readers[2].get("secret_hash").is_none());

    Ok(())
}

#[laravel::test]
async fn an_environment_with_no_readers_lists_none(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let [development, ..] = environments().await?;
    create!(SdkConnection::factory() { environment: &development }).await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("readers", 0);

    Ok(())
}

/// A delivery to `webhook` of the event `event_id`, `minutes_ago`.
async fn delivery(
    webhook: &Webhook,
    event_id: &str,
    attempt: i32,
    status_code: Option<i32>,
    minutes_ago: i64,
) -> laravel::Result<WebhookDelivery> {
    create!(WebhookDelivery::factory() {
        webhook: webhook,
        event_id: event_id,
        attempt: attempt,
        status_code: status_code,
        created_at: laravel::now().minus(minutes_ago.minutes()).timestamp(),
    })
    .await
}

fn webhook_row<'a>(props: &'a Value, name: &str) -> &'a Value {
    props["webhooks"]
        .as_array()
        .and_then(|webhooks| webhooks.iter().find(|webhook| webhook["name"] == name))
        .unwrap_or_else(|| panic!("no webhook named {name}"))
}

#[laravel::test]
async fn viewers_and_editors_get_no_webhooks(app: Application) -> laravel::Result<()> {
    let viewer = User::factory().viewer().create().await?;
    let editor = User::factory().editor().create().await?;
    environments().await?;
    let webhook = Webhook::factory().create().await?;
    delivery(&webhook, "msg_1", 5, Some(500), 1).await?;

    for user in [&viewer, &editor] {
        app.get("/dashboard")
            .acting_as(user)
            .await
            .assert_inertia()
            .missing("webhooks")
            .equals("environments.1.health", "no_readers");
    }

    Ok(())
}

#[laravel::test]
async fn each_webhook_shows_the_status_of_its_latest_delivery(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    environments().await?;
    let healthy = create!(Webhook::factory() { name: "Healthy" }).await?;
    delivery(&healthy, "msg_1", 1, Some(500), 10).await?;
    delivery(&healthy, "msg_1", 2, Some(204), 9).await?;
    let failing = create!(Webhook::factory() { name: "Failing" }).await?;
    let retried = delivery(&failing, "msg_2", 2, Some(503), 1).await?;
    let gave_up = create!(Webhook::factory() { name: "Gave up" }).await?;
    delivery(&gave_up, "msg_3", 5, None, 1).await?;
    let disabled = create!(Webhook::factory() { name: "Disabled", enabled: false }).await?;
    delivery(&disabled, "msg_4", 1, Some(500), 1).await?;
    create!(Webhook::factory() { name: "Quiet" }).await?;

    let props = dashboard(&app, &user, "").await;

    assert_eq!(webhook_row(&props, "Healthy")["status"], json!({ "kind": "healthy" }));
    let next_retry_at = retried.created_at + 5.minutes();
    assert_eq!(
        webhook_row(&props, "Failing")["status"],
        json!({ "kind": "failing", "next_retry_at": next_retry_at })
    );
    assert_eq!(
        webhook_row(&props, "Gave up")["status"],
        json!({ "kind": "gave_up", "attempts": 5 })
    );
    assert_eq!(webhook_row(&props, "Disabled")["status"], json!({ "kind": "disabled" }));
    assert_eq!(
        webhook_row(&props, "Quiet")["status"],
        json!({ "kind": "no_deliveries" })
    );

    Ok(())
}

#[laravel::test]
async fn a_webhook_counts_the_events_it_delivered_in_the_last_day(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    environments().await?;
    let webhook = Webhook::factory().create().await?;
    delivery(&webhook, "msg_retried", 1, Some(500), 60).await?;
    delivery(&webhook, "msg_retried", 2, Some(200), 59).await?;
    delivery(&webhook, "msg_failed", 1, None, 30).await?;
    delivery(&webhook, "msg_delivered", 1, Some(200), 20).await?;
    delivery(&webhook, "msg_old", 1, Some(200), 25 * 60).await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("webhooks.0.sent", 3)
        .equals("webhooks.0.delivered", 2);

    Ok(())
}

#[laravel::test]
async fn the_webhooks_are_the_ones_that_hear_the_environment(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let [_, production, staging] = environments().await?;
    create!(Webhook::factory() { name: "Every environment" }).await?;
    create!(Webhook::factory() { name: "Production only", environment: &production }).await?;
    create!(Webhook::factory() { name: "Staging only", environment: &staging }).await?;

    let props = dashboard(&app, &user, "").await;

    let names: Vec<&str> = props["webhooks"]
        .as_array()
        .map(|webhooks| webhooks.iter().filter_map(|webhook| webhook["name"].as_str()).collect())
        .unwrap_or_default();
    assert_eq!(names, ["Every environment", "Production only"]);
    assert_eq!(webhook_row(&props, "Every environment")["environment_id"], Value::Null);

    Ok(())
}

#[laravel::test]
async fn a_failing_webhook_marks_the_environments_it_hears(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let [_, production, staging] = environments().await?;
    let failing = create!(Webhook::factory() { environment: &staging }).await?;
    delivery(&failing, "msg_1", 1, Some(500), 1).await?;
    let switched_off = create!(Webhook::factory() { environment: &production, enabled: false }).await?;
    delivery(&switched_off, "msg_2", 5, Some(500), 1).await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("environments.0.health", "no_readers")
        .equals("environments.1.health", "no_readers")
        .equals("environments.2.health", "failing");

    Ok(())
}

fn at(time: &str) -> Timestamp {
    time.parse().expect("a valid time")
}

/// `requests` in the hour starting at `hour`, `unchanged` of them 304s.
async fn usage(reader: Reader<'_>, hour: &str, requests: i64, unchanged: i64) -> laravel::Result<ReaderUsage> {
    match reader {
        Reader::Connection(connection) => {
            create!(ReaderUsage::factory() {
                sdk_connection: connection,
                hour: at(hour),
                requests: requests,
                unchanged: unchanged,
            })
            .await
        }
        Reader::Key(key) => {
            create!(ReaderUsage::factory() {
                sdk_connection_id: None::<u64>,
                api_key: key,
                hour: at(hour),
                requests: requests,
                unchanged: unchanged,
            })
            .await
        }
    }
}

#[derive(Clone, Copy)]
enum Reader<'a> {
    Connection(&'a SdkConnection),
    Key(&'a ApiKey),
}

#[laravel::test]
async fn the_hourly_line_holds_the_environments_last_24_hours(app: Application) -> laravel::Result<()> {
    app.travel_to(at("2026-12-17T14:25:00Z"));
    let user = admin().await?;
    let [_, production, staging] = environments().await?;
    let web = create!(SdkConnection::factory() { environment: &production }).await?;
    let (service, _) = ApiKey::issue(&production, None, "Checkout service").await?;
    let staging_app = create!(SdkConnection::factory() { environment: &staging }).await?;
    usage(Reader::Connection(&web), "2026-12-17T14:00:00Z", 5, 2).await?;
    usage(Reader::Key(&service), "2026-12-17T14:00:00Z", 1, 0).await?;
    usage(Reader::Connection(&web), "2026-12-17T10:00:00Z", 3, 0).await?;
    usage(Reader::Connection(&web), "2026-12-16T15:00:00Z", 2, 0).await?;
    // The hour before the window opens...
    usage(Reader::Connection(&web), "2026-12-16T14:00:00Z", 100, 0).await?;
    usage(Reader::Connection(&staging_app), "2026-12-17T14:00:00Z", 7, 0).await?;

    let props = dashboard(&app, &user, "").await;

    let hourly = props["hourly"].as_array().cloned().unwrap_or_default();
    assert_eq!(hourly.len(), 24);
    assert_eq!(
        hourly[0],
        json!({ "hour": at("2026-12-16T15:00:00Z"), "requests": 2, "unchanged": 0 })
    );
    assert_eq!(
        hourly[19],
        json!({ "hour": at("2026-12-17T10:00:00Z"), "requests": 3, "unchanged": 0 })
    );
    assert_eq!(hourly[22]["requests"], 0);
    assert_eq!(
        hourly[23],
        json!({ "hour": at("2026-12-17T14:00:00Z"), "requests": 6, "unchanged": 2 })
    );
    assert_eq!(props["environments"][1]["requests_24h"], 11);
    assert_eq!(props["environments"][2]["requests_24h"], 7);
    assert_eq!(props["environments"][0]["requests_24h"], 0);

    Ok(())
}

#[laravel::test]
async fn streams_open_counts_the_environments_connections(app: Application) -> laravel::Result<()> {
    app.freeze_second();
    let user = admin().await?;
    let [_, production, staging] = environments().await?;
    let web = create!(SdkConnection::factory() { environment: &production }).await?;
    let staging_app = create!(SdkConnection::factory() { environment: &staging }).await?;
    for (process, connection, streams) in [
        ("server-a", &web, 2),
        ("server-b", &web, 1),
        ("server-a", &staging_app, 4),
    ] {
        db::table("open_streams")
            .insert(db::values! {
                process: process,
                sdk_connection_id: connection.id,
                streams: streams,
                updated_at: laravel::now().timestamp(),
            })
            .await?;
    }

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("tiles.streams_open", 3);

    Ok(())
}

#[laravel::test]
async fn each_card_says_how_the_environment_is_read(app: Application) -> laravel::Result<()> {
    app.travel_to(at("2026-12-17T14:25:00Z"));
    let user = admin().await?;
    let viewer = User::factory().viewer().create().await?;
    let [_, production, staging] = environments().await?;
    let web = create!(SdkConnection::factory() { environment: &production }).await?;
    create!(SdkConnection::factory() { environment: &staging }).await?;
    usage(Reader::Connection(&web), "2026-12-17T14:00:00Z", 5, 0).await?;
    let failing = create!(Webhook::factory() { environment: &production }).await?;
    delivery(&failing, "msg_1", 1, Some(500), 1).await?;

    let as_admin = dashboard(&app, &user, "").await;
    let as_viewer = dashboard(&app, &viewer, "").await;

    let health = |props: &Value| -> Vec<Value> {
        props["environments"]
            .as_array()
            .map(|environments| {
                environments
                    .iter()
                    .map(|environment| environment["health"].clone())
                    .collect()
            })
            .unwrap_or_default()
    };
    assert_eq!(
        health(&as_admin),
        [json!("no_readers"), json!("failing"), json!("quiet")]
    );
    assert_eq!(
        health(&as_viewer),
        [json!("no_readers"), json!("healthy"), json!("quiet")]
    );

    Ok(())
}

#[laravel::test]
async fn each_reader_shows_its_requests_and_last_use(app: Application) -> laravel::Result<()> {
    app.travel_to(at("2026-12-17T14:25:00Z"));
    let user = admin().await?;
    let [_, production, _] = environments().await?;
    let web = create!(SdkConnection::factory() { name: "Web app", environment: &production }).await?;
    let (service, _) = ApiKey::issue(&production, None, "Checkout service").await?;
    usage(Reader::Connection(&web), "2026-12-17T14:00:00Z", 5, 1).await?;
    usage(Reader::Connection(&web), "2026-12-17T09:00:00Z", 4, 0).await?;
    usage(Reader::Key(&service), "2026-12-17T13:00:00Z", 2, 0).await?;
    db::table("sdk_connections")
        .filter(db::col("id").eq(web.id))
        .update(db::values! { last_used_at: at("2026-12-17T14:20:00Z") })
        .await?;

    let props = dashboard(&app, &user, "").await;

    let web = &props["readers"][0];
    assert_eq!(web["name"], "Web app");
    assert_eq!(web["requests_24h"], 9);
    assert_eq!(web["last_used_at"], json!(at("2026-12-17T14:20:00Z")));
    let service = &props["readers"][1];
    assert_eq!(service["requests_24h"], 2);
    assert_eq!(service["last_used_at"], Value::Null);

    Ok(())
}
