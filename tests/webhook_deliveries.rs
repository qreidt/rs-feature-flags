use app::models::{Webhook, WebhookDelivery};
use laravel::model::create;
use laravel::testing::prelude::*;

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
