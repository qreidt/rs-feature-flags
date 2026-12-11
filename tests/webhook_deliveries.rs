use app::jobs::DeliverWebhook;
use app::models::{Webhook, WebhookDelivery};
use laravel::http::Method;
use laravel::http::client;
use laravel::model::{create, update};
use laravel::testing::prelude::*;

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
