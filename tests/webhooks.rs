use app::models::{Environment, Webhook, WebhookEvent};
use laravel::crypt;
use laravel::db;
use laravel::db::Json;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

fn is_secret(secret: &str) -> bool {
    secret
        .strip_prefix("whsec_")
        .is_some_and(|rest| rest.len() == 32 && rest.chars().all(|c| c.is_ascii_alphanumeric()))
}

#[laravel::test]
async fn the_factory_makes_an_enabled_webhook_with_a_secret(_app: Application) -> laravel::Result<()> {
    Webhook::factory().create().await?;

    let saved = Webhook::query().first_or_fail().await?;

    assert!(saved.url.starts_with("https://"), "{}", saved.url);
    assert_eq!(saved.environment_id, None);
    assert_eq!(*saved.events, [WebhookEvent::FlagsPublished]);
    assert!(saved.enabled);
    assert!(
        is_secret(&saved.secret),
        "{} isn't a signing secret",
        saved.secret.as_str()
    );

    Ok(())
}

#[laravel::test]
async fn new_secrets_differ(_app: Application) -> laravel::Result<()> {
    let (one, two) = (Webhook::new_secret(), Webhook::new_secret());

    assert!(is_secret(&one) && is_secret(&two));
    assert_ne!(one, two);

    Ok(())
}

#[laravel::test]
async fn events_save_and_serialize_by_their_names(_app: Application) -> laravel::Result<()> {
    let events = vec![WebhookEvent::FlagsPublished, WebhookEvent::SavedGroupUpdated];
    create!(Webhook::factory() { events: Json(events.clone()) }).await?;

    let saved = Webhook::query().first_or_fail().await?;

    assert_eq!(*saved.events, events);
    let json = serde_json::to_value(&saved)?;
    assert_eq!(json["events"], json!(["flags.published", "saved_group.updated"]));
    assert!(json.get("secret").is_none(), "{json} holds the secret");

    Ok(())
}

#[laravel::test]
async fn the_secret_is_stored_encrypted(_app: Application) -> laravel::Result<()> {
    let webhook = Webhook::factory().create().await?;

    let id = webhook.id;
    let stored = db::query!("SELECT secret FROM webhooks WHERE id = {id}")
        .scalar::<String>()
        .await?
        .expect("a secret");

    assert!(!stored.contains(webhook.secret.as_str()), "{stored} holds the secret");
    assert_eq!(crypt::decrypt_string(&stored)?, webhook.secret.as_str());

    Ok(())
}

#[laravel::test]
async fn deleting_an_environment_deletes_its_webhooks(_app: Application) -> laravel::Result<()> {
    let staging = create!(Environment::factory() { key: "staging" }).await?;
    create!(Webhook::factory() { environment_id: Some(staging.id) }).await?;
    let everywhere = Webhook::factory().create().await?;

    staging.delete().await?;

    let left = Webhook::query().get().await?;
    assert_eq!(
        left.iter().map(|webhook| webhook.id).collect::<Vec<_>>(),
        [everywhere.id]
    );

    Ok(())
}
