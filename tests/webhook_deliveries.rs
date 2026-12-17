use app::jobs::DeliverWebhook;
use app::models::{Environment, Flag, FlagEnvironment, TargetingRule, User, Webhook, WebhookDelivery, WebhookEvent};
use laravel::db::Json;
use laravel::http::Method;
use laravel::http::client;
use laravel::model::{create, update};
use laravel::queue::{self, QueueFake};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const BODY: &str = r#"{"id":"msg_test","event":"flags.published"}"#;

fn delivery(webhook: &Webhook, event: &str) -> DeliverWebhook {
    DeliverWebhook {
        webhook: webhook.clone(),
        event: event.to_owned(),
        event_id: "msg_test".to_owned(),
        body: BODY.to_owned(),
    }
}

async fn deliveries() -> laravel::Result<Vec<WebhookDelivery>> {
    WebhookDelivery::query().order_by(WebhookDelivery::id.asc()).get().await
}

#[test]
fn signs_the_standard_webhooks_example() {
    // The example in the Standard Webhooks spec, so its libraries verify what we send.
    assert_eq!(
        Webhook::signature(
            "whsec_MfKQ9r8GKYqrTwjUPD8ILPZIo2LaLaSw",
            "msg_p5jXN8AQM9LWM0D4loKWxJek",
            1614265330,
            r#"{"test": 2432232314}"#,
        ),
        "v1,g0hM9SsE+OTPJTGt/tmIKtSyZlE3uFJELVlNIOLJ1OE=",
    );
}

#[test]
fn every_new_secret_is_a_standard_webhooks_key() {
    for _ in 0..20 {
        let secret = Webhook::new_secret();
        let signature = Webhook::signature(&secret, "msg_1", 1, "{}");
        assert!(signature.starts_with("v1,"), "{signature}");
    }
}

#[laravel::test]
async fn a_webhook_keeps_its_deliveries_until_it_is_deleted(app: Application) -> laravel::Result<()> {
    let webhook = Webhook::factory().create().await?;
    let other = Webhook::factory().create().await?;
    create!(WebhookDelivery::factory() { webhook: &webhook, attempt: 1, status_code: Some(500) }).await?;
    create!(WebhookDelivery::factory() { webhook: &webhook, attempt: 2, status_code: Some(200) }).await?;
    create!(WebhookDelivery::factory() { webhook: &other }).await?;

    let deliveries = webhook.deliveries().get().await?;
    assert_eq!(deliveries.len(), 2);
    assert_eq!(deliveries[0].event, "flags.published");
    assert!(deliveries[0].event_id.starts_with("msg_"));
    assert_eq!(deliveries[1].status_code, Some(200));
    assert_eq!(deliveries[1].error, None);

    webhook.delete().await?;
    app.assert_database_count("webhook_deliveries", 1).await;

    Ok(())
}

#[laravel::test]
async fn a_delivery_posts_the_body_signed_and_records_the_attempt(app: Application) -> laravel::Result<()> {
    let http = client::fake().with("deploy.example.com/*", 204);
    let webhook = create!(Webhook::factory() { url: "https://deploy.example.com/hooks" }).await?;

    app.job(delivery(&webhook, "flags.published")).await.assert_succeeded();

    let [request] = <[_; 1]>::try_from(http.sent()).expect("one request");
    assert_eq!(request.method(), Method::POST);
    assert_eq!(request.url(), "https://deploy.example.com/hooks");
    assert_eq!(request.body(), BODY.as_bytes());
    assert_eq!(request.header("content-type"), Some("application/json"));
    assert_eq!(request.header("webhook-id"), Some("msg_test"));
    let timestamp: i64 = request
        .header("webhook-timestamp")
        .and_then(|text| text.parse().ok())
        .expect("a timestamp in seconds");
    assert!((laravel::now().timestamp().as_second() - timestamp).abs() < 5);
    assert_eq!(
        request.header("webhook-signature"),
        Some(Webhook::signature(&webhook.secret, "msg_test", timestamp, BODY).as_str()),
    );

    let [recorded] = <[_; 1]>::try_from(deliveries().await?).expect("one delivery");
    assert_eq!(recorded.webhook_id, webhook.id);
    assert_eq!(recorded.event, "flags.published");
    assert_eq!(recorded.event_id, "msg_test");
    assert_eq!(recorded.attempt, 1);
    assert_eq!(recorded.status_code, Some(204));
    assert_eq!(recorded.error, None);

    Ok(())
}

#[laravel::test]
async fn a_failing_webhook_is_retried_on_the_schedule_then_given_up(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("*", 500);
    let webhook = Webhook::factory().create().await?;

    for (attempt, wait) in [(1, 1.minutes()), (2, 5.minutes()), (3, 30.minutes()), (4, 2.hours())] {
        app.job(delivery(&webhook, "flags.published"))
            .attempt(attempt)
            .await
            .assert_released_after(wait);
    }
    app.job(delivery(&webhook, "flags.published"))
        .attempt(5)
        .await
        .assert_failed();

    let recorded = deliveries().await?;
    assert_eq!(
        recorded.iter().map(|row| row.attempt).collect::<Vec<_>>(),
        [1, 2, 3, 4, 5]
    );
    assert!(recorded.iter().all(|row| row.status_code == Some(500)));

    Ok(())
}

#[laravel::test]
async fn no_response_records_why_and_is_retried(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("*", client::failed_connection());
    let webhook = Webhook::factory().create().await?;

    app.job(delivery(&webhook, "flags.published"))
        .await
        .assert_released_after(1.minutes());

    let [recorded] = <[_; 1]>::try_from(deliveries().await?).expect("one delivery");
    assert_eq!(recorded.status_code, None);
    assert!(recorded.error.as_deref().is_some_and(|error| !error.is_empty()));

    Ok(())
}

#[laravel::test]
async fn an_attempt_signs_with_the_secret_it_has_then(app: Application) -> laravel::Result<()> {
    let http = client::fake();
    let webhook = Webhook::factory().create().await?;
    let job = delivery(&webhook, "flags.published");
    let mut rotated = Webhook::find_or_fail(webhook.id).await?;
    update!(rotated {
        secret: Webhook::new_secret()
    })
    .await?;
    let rotated = Webhook::find_or_fail(webhook.id).await?;

    app.job(job).await.assert_succeeded();

    let [request] = <[_; 1]>::try_from(http.sent()).expect("one request");
    let timestamp: i64 = request
        .header("webhook-timestamp")
        .and_then(|text| text.parse().ok())
        .expect("a timestamp");
    let signature = request.header("webhook-signature").expect("a signature");
    assert_eq!(
        signature,
        Webhook::signature(&rotated.secret, "msg_test", timestamp, BODY)
    );
    assert_ne!(
        signature,
        Webhook::signature(&webhook.secret, "msg_test", timestamp, BODY)
    );

    Ok(())
}

#[laravel::test]
async fn a_disabled_webhook_gets_nothing_but_a_ping(app: Application) -> laravel::Result<()> {
    let http = client::fake();
    let webhook = create!(Webhook::factory() { enabled: false }).await?;

    app.job(delivery(&webhook, "flags.published")).await.assert_deleted();
    http.assert_nothing_sent();
    app.assert_database_count("webhook_deliveries", 0).await;

    app.job(delivery(&webhook, "ping")).await.assert_succeeded();
    http.assert_sent_count(1);

    Ok(())
}

/// Each queued delivery as the webhook's name and the body it would send.
fn queued(queue: &QueueFake) -> Vec<(String, Value)> {
    queue
        .pushed::<DeliverWebhook>()
        .iter()
        .map(|pushed| {
            let job = pushed.job();
            let body: Value = serde_json::from_str(&job.body).expect("a JSON body");
            assert_eq!(body["id"], job.event_id.as_str());
            assert_eq!(body["event"], job.event.as_str());
            (job.webhook.name.clone(), body)
        })
        .collect()
}

#[laravel::test]
async fn publishing_sends_each_changed_environment_to_the_webhooks_hearing_it(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let admin = create!(User::factory() { name: "Ana Souza" }).await?;
    create!(Flag::factory() { key: "checkout-redesign" }).await?;
    create!(Environment::factory() { key: "production" }).await?;
    let staging = create!(Environment::factory() { key: "staging" }).await?;
    let development = create!(Environment::factory() { key: "development" }).await?;
    create!(Webhook::factory() { name: "Everywhere" }).await?;
    create!(Webhook::factory() { name: "Staging", environment_id: Some(staging.id) }).await?;
    create!(Webhook::factory() { name: "Development", environment_id: Some(development.id) }).await?;
    create!(Webhook::factory() { name: "Disabled", enabled: false }).await?;
    create!(Webhook::factory() {
        name: "Groups only",
        events: Json(vec![WebhookEvent::SavedGroupUpdated]),
    })
    .await?;

    for environment in ["staging", "production"] {
        app.put(format!("/flags/checkout-redesign/environments/{environment}"))
            .acting_as(&admin)
            .json(json!({ "enabled": true }))
            .await
            .assert_redirect();
    }
    app.put("/flags/checkout-redesign/default-value")
        .acting_as(&admin)
        .json(json!({ "default_value": "true" }))
        .await
        .assert_redirect();
    queue.assert_nothing_pushed();

    app.post("/flags/checkout-redesign/revisions/2/publications")
        .acting_as(&admin)
        .json(json!({ "comment": "Launch" }))
        .await
        .assert_redirect();

    let mut sent = queued(&queue);
    sent.sort_by_key(|(name, body)| (name.clone(), body["environment"]["key"].to_string()));
    let to: Vec<(&str, &str)> = sent
        .iter()
        .map(|(name, body)| (name.as_str(), body["environment"]["key"].as_str().expect("a key")))
        .collect();
    assert_eq!(
        to,
        [
            ("Everywhere", "production"),
            ("Everywhere", "staging"),
            ("Staging", "staging")
        ]
    );

    let staging_event = &sent[2].1;
    assert_eq!(staging_event["event"], "flags.published");
    assert!(staging_event["id"].as_str().is_some_and(|id| id.starts_with("msg_")));
    assert!(
        staging_event["occurred_at"]
            .as_str()
            .is_some_and(|at| at.ends_with('Z'))
    );
    assert_eq!(
        staging_event["flag"],
        json!({ "key": "checkout-redesign", "value_type": "boolean" })
    );
    assert_eq!(
        staging_event["revision"],
        json!({
            "number": 2,
            "comment": "Launch",
            "published_by": "Ana Souza",
            "summary": "default value changed · staging: switched on",
        })
    );
    assert_eq!(
        staging_event["changes"],
        json!([
            { "kind": "default_value", "from": false, "to": true },
            { "kind": "switch", "from": false, "to": true },
        ])
    );
    assert_eq!(
        sent[1].1["id"], staging_event["id"],
        "one event, sent to each webhook hearing it"
    );
    assert_ne!(sent[0].1["id"], staging_event["id"], "an event per environment");
    assert_eq!(
        sent[0].1["revision"]["summary"],
        "default value changed · production: switched on"
    );

    Ok(())
}

#[laravel::test]
async fn a_published_rollout_sends_both_percentages_and_not_the_rule(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let admin = User::factory().create().await?;
    let flag = create!(Flag::factory() { key: "checkout-redesign" }).await?;
    let production = create!(Environment::factory() { key: "production" }).await?;
    let row = create!(FlagEnvironment::factory() { flag: &flag, environment: &production }).await?;
    let rule = create!(TargetingRule::factory().rollout(25) { flag_environment: &row }).await?;
    create!(Webhook::factory() { name: "Everywhere" }).await?;

    app.put(format!(
        "/flags/checkout-redesign/environments/production/rules/{}/rollout",
        rule.id
    ))
    .acting_as(&admin)
    .json(json!({ "rollout_percentage": "50" }))
    .await
    .assert_redirect();
    app.post("/flags/checkout-redesign/revisions/2/publications")
        .acting_as(&admin)
        .json(json!({}))
        .await
        .assert_redirect();

    let sent = queued(&queue);
    assert_eq!(sent.len(), 1);
    assert_eq!(
        sent[0].1["changes"],
        json!([{
            "kind": "rollout",
            "number": 1,
            "from": { "percentage": 25, "hash_attribute": "id" },
            "to": { "percentage": 50, "hash_attribute": "id" },
        }])
    );

    Ok(())
}

#[laravel::test]
async fn group_changes_reach_every_webhook_hearing_them(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let editor = User::factory().editor().create().await?;
    let staging = create!(Environment::factory() { key: "staging" }).await?;
    let groups = vec![WebhookEvent::SavedGroupUpdated];
    create!(Webhook::factory() { name: "Staging groups", environment_id: Some(staging.id), events: Json(groups.clone()) })
        .await?;
    create!(Webhook::factory() { name: "Off", enabled: false, events: Json(groups) }).await?;
    create!(Webhook::factory() { name: "Flags only" }).await?;

    let ids = "u_secret_1, u_secret_2";
    app.post("/saved-groups")
        .acting_as(&editor)
        .form([
            ("key", "beta-testers"),
            ("name", "Beta testers"),
            ("kind", "ids"),
            ("attribute", "id"),
            ("ids", ids),
        ])
        .await
        .assert_redirect();
    let edit = |name: &'static str| {
        app.put("/saved-groups/beta-testers").acting_as(&editor).form([
            ("name", name),
            ("attribute", "id"),
            ("ids", ids),
        ])
    };
    edit("Beta testers").await.assert_redirect();
    edit("Testers").await.assert_redirect();
    app.delete("/saved-groups/beta-testers")
        .acting_as(&editor)
        .await
        .assert_redirect();

    let sent = queued(&queue);
    let changes: Vec<(&str, &Value)> = sent
        .iter()
        .map(|(name, body)| (name.as_str(), &body["saved_group"]["change"]))
        .collect();
    assert_eq!(
        changes,
        [
            ("Staging groups", &json!("created")),
            ("Staging groups", &json!("updated")),
            ("Staging groups", &json!("deleted")),
        ],
        "an edit that changes nothing sends nothing"
    );
    assert_eq!(sent[1].1["event"], "saved_group.updated");
    assert_eq!(
        sent[1].1["saved_group"],
        json!({ "key": "beta-testers", "name": "Testers", "kind": "ids", "change": "updated" })
    );
    assert!(sent.iter().all(|(_, body)| !body.to_string().contains("u_secret")));

    Ok(())
}

#[laravel::test]
async fn send_test_queues_a_ping_for_admins_only(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let admin = User::factory().create().await?;
    let webhook = create!(Webhook::factory() { name: "Deploy bot", enabled: false }).await?;
    let pings = format!("/webhooks/{}/pings", webhook.id);

    app.post(&pings).await.assert_redirect_to("/login");
    for user in [
        User::factory().editor().create().await?,
        User::factory().viewer().create().await?,
    ] {
        app.post(&pings).acting_as(&user).await.assert_forbidden();
    }
    queue.assert_nothing_pushed();

    let page = app
        .post(&pings)
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_ok()
        .assert_inertia();
    page.component("Webhooks/Show");

    let [(name, body)] = <[_; 1]>::try_from(queued(&queue)).expect("one ping");
    assert_eq!(name, "Deploy bot");
    assert_eq!(body["event"], "ping");
    assert_eq!(body["webhook"], json!({ "name": "Deploy bot" }));
    assert_eq!(page.page().flash["ping"], body["id"]);

    Ok(())
}

#[laravel::test]
async fn the_page_lists_the_newest_twenty_deliveries(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let webhook = Webhook::factory().create().await?;
    for attempt in 1..=25 {
        create!(WebhookDelivery::factory() { webhook: &webhook, attempt }).await?;
    }
    create!(WebhookDelivery::factory() {
        webhook: &webhook,
        event: "ping",
        attempt: 99,
        status_code: None,
        error: Some("Timed out after 10 seconds"),
    })
    .await?;
    WebhookDelivery::factory().create().await?;

    app.get(format!("/webhooks/{}", webhook.id))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("deliveries", 20)
        .equals("deliveries.0.event", "ping")
        .equals("deliveries.0.attempt", 99)
        .equals("deliveries.0.status_code", Value::Null)
        .equals("deliveries.0.error", "Timed out after 10 seconds")
        .equals("deliveries.1.attempt", 25)
        .equals("deliveries.1.status_code", 200)
        .equals("deliveries.19.attempt", 7);

    Ok(())
}
