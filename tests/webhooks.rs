use app::models::{AuditEvent, Environment, User, Webhook, WebhookEvent};
use laravel::crypt;
use laravel::db;
use laravel::db::Json;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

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

/// The JSON a form sends for a production webhook that hears publishes.
fn deploy_bot(url: &str, environment: Option<u64>) -> Value {
    json!({
        "name": "Deploy bot",
        "url": url,
        "environment_id": environment,
        "events": ["flags.published"],
        "enabled": true,
    })
}

async fn last_event() -> laravel::Result<AuditEvent> {
    AuditEvent::query()
        .order_by(AuditEvent::id.desc())
        .first_or_fail()
        .await
}

#[laravel::test]
async fn a_guest_is_sent_from_every_route_to_sign_in(app: Application) -> laravel::Result<()> {
    let webhook = Webhook::factory().create().await?;
    let page = format!("/webhooks/{}", webhook.id);

    app.get("/webhooks").await.assert_redirect_to("/login");
    app.get("/webhooks/create").await.assert_redirect_to("/login");
    app.get(&page).await.assert_redirect_to("/login");
    app.post("/webhooks")
        .form([
            ("name", "Deploy bot"),
            ("url", "https://deploy.example.com/hooks"),
            ("events[]", "flags.published"),
        ])
        .await
        .assert_redirect_to("/login");
    app.get(format!("{page}/edit")).await.assert_redirect_to("/login");
    app.put(&page)
        .form([
            ("name", "Changed"),
            ("url", "https://changed.example.com"),
            ("events[]", "flags.published"),
        ])
        .await
        .assert_redirect_to("/login");
    app.put(format!("{page}/secret")).await.assert_redirect_to("/login");
    app.delete(&page).await.assert_redirect_to("/login");

    app.assert_database_count("webhooks", 1).await;
    let unchanged = Webhook::find_or_fail(webhook.id).await?;
    assert_eq!(unchanged.name, webhook.name);
    assert_eq!(unchanged.secret.as_str(), webhook.secret.as_str());

    Ok(())
}

#[laravel::test]
async fn only_admins_reach_webhooks(app: Application) -> laravel::Result<()> {
    let webhook = Webhook::factory().create().await?;
    let page = format!("/webhooks/{}", webhook.id);

    for user in [
        User::factory().editor().create().await?,
        User::factory().viewer().create().await?,
    ] {
        app.get("/webhooks").acting_as(&user).await.assert_forbidden();
        app.get("/webhooks/create").acting_as(&user).await.assert_forbidden();
        app.get(&page).acting_as(&user).await.assert_forbidden();
        app.post("/webhooks")
            .acting_as(&user)
            .json(deploy_bot("https://deploy.example.com/hooks", None))
            .await
            .assert_forbidden();
        app.get(format!("{page}/edit"))
            .acting_as(&user)
            .await
            .assert_forbidden();
        app.put(&page)
            .acting_as(&user)
            .json(deploy_bot("https://changed.example.com/hooks", None))
            .await
            .assert_forbidden();
        app.put(format!("{page}/secret"))
            .acting_as(&user)
            .await
            .assert_forbidden();
        app.delete(&page).acting_as(&user).await.assert_forbidden();
    }
    app.assert_database_count("webhooks", 1).await;
    let unchanged = Webhook::find_or_fail(webhook.id).await?;
    assert_eq!(unchanged.url, webhook.url);
    assert_eq!(unchanged.secret.as_str(), webhook.secret.as_str());

    Ok(())
}

#[laravel::test]
async fn the_list_sends_every_webhook_by_name_without_secrets(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let staging = create!(Environment::factory() { key: "staging" }).await?;
    create!(Webhook::factory() { name: "Purge cache", environment_id: Some(staging.id), enabled: false }).await?;
    create!(Webhook::factory() {
        name: "Deploy bot",
        events: Json(vec![WebhookEvent::FlagsPublished, WebhookEvent::SavedGroupUpdated]),
    })
    .await?;

    app.get("/webhooks")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Webhooks/Index")
        .has_count("webhooks", 2)
        .equals("webhooks.0.name", "Deploy bot")
        .equals("webhooks.0.environment", Value::Null)
        .equals("webhooks.0.events", json!(["flags.published", "saved_group.updated"]))
        .equals("webhooks.0.enabled", true)
        .equals("webhooks.1.name", "Purge cache")
        .equals("webhooks.1.environment.key", "staging")
        .equals("webhooks.1.enabled", false)
        .missing("webhooks.0.secret")
        .missing("webhooks.1.secret");

    Ok(())
}

#[laravel::test]
async fn the_form_offers_environments_and_events(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    create!(Environment::factory() { key: "production" }).await?;

    app.get("/webhooks/create")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Webhooks/Create")
        .equals("environments.0.key", "production")
        .equals("events", json!(["flags.published", "saved_group.updated"]));

    Ok(())
}

#[laravel::test]
async fn creating_stores_a_webhook_with_a_new_secret(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let production = create!(Environment::factory() { key: "production" }).await?;

    let response = app
        .post("/webhooks")
        .acting_as(&admin)
        .json(deploy_bot("https://deploy.example.com/hooks", Some(production.id)))
        .await;

    let webhook = Webhook::query().first_or_fail().await?;
    response.assert_redirect_to(format!("/webhooks/{}", webhook.id));
    assert_eq!(webhook.name, "Deploy bot");
    assert_eq!(webhook.url, "https://deploy.example.com/hooks");
    assert_eq!(webhook.environment_id, Some(production.id));
    assert_eq!(*webhook.events, [WebhookEvent::FlagsPublished]);
    assert!(webhook.enabled);
    assert!(
        is_secret(&webhook.secret),
        "{} isn't a signing secret",
        webhook.secret.as_str()
    );

    let event = last_event().await?;
    assert_eq!(event.action, "webhook.created");
    assert_eq!(event.subject_type, "webhook");
    assert_eq!(event.subject_label, "Deploy bot");
    assert_eq!(
        event.details,
        json!({
            "url": "https://deploy.example.com/hooks",
            "environment": "production",
            "events": ["flags.published"],
            "enabled": true,
        })
    );
    assert!(!event.details.to_string().contains(webhook.secret.as_str()));

    Ok(())
}

#[laravel::test]
async fn an_unticked_switch_saves_a_disabled_webhook(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    app.post("/webhooks")
        .acting_as(&admin)
        .form([
            ("name", "Deploy bot"),
            ("url", "https://deploy.example.com/hooks"),
            ("environment_id", ""),
            ("events[]", "flags.published"),
            ("events[]", "saved_group.updated"),
        ])
        .await
        .assert_redirect();

    let webhook = Webhook::query().first_or_fail().await?;
    assert!(!webhook.enabled);
    assert_eq!(webhook.environment_id, None);
    assert_eq!(*webhook.events, WebhookEvent::ALL);

    Ok(())
}

#[laravel::test]
async fn bad_input_is_rejected(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let post = |body: Value| app.post("/webhooks").acting_as(&admin).json(body);
    let https = "The URL must use https, except http://localhost and http://127.0.0.1.";

    for (url, message) in [
        ("http://deploy.example.com/hooks", https),
        ("http://localhost.example.com/hooks", https),
        ("ftp://deploy.example.com/hooks", "URL"),
        ("deploy.example.com/hooks", "URL"),
        ("", "required"),
    ] {
        post(deploy_bot(url, None))
            .await
            .assert_invalid_messages(&[("url", message)]);
    }

    let mut body = deploy_bot("https://deploy.example.com/hooks", None);
    body["events"] = json!([]);
    post(body.clone())
        .await
        .assert_invalid_messages(&[("events", "Choose at least one event.")]);
    body.as_object_mut().expect("an object").remove("events");
    post(body.clone())
        .await
        .assert_invalid_messages(&[("events", "Choose at least one event.")]);

    let mut body = deploy_bot("https://deploy.example.com/hooks", None);
    body["events"] = json!(["flag.deleted"]);
    post(body).await.assert_invalid(&["events.0"]);

    post(deploy_bot("https://deploy.example.com/hooks", Some(999)))
        .await
        .assert_invalid_messages(&[("environment_id", "Choose an environment from the list.")]);

    let mut body = deploy_bot("https://deploy.example.com/hooks", None);
    body["name"] = json!("a".repeat(101));
    post(body).await.assert_invalid_messages(&[("name", "100")]);

    app.assert_database_count("webhooks", 0).await;

    for url in [
        "http://localhost:3000/hooks",
        "http://127.0.0.1/hooks",
        "HTTPS://deploy.example.com/hooks",
    ] {
        post(deploy_bot(url, None)).await.assert_redirect();
    }
    app.assert_database_count("webhooks", 3).await;

    Ok(())
}

#[laravel::test]
async fn the_page_shows_the_secret(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let staging = create!(Environment::factory() { key: "staging" }).await?;
    let webhook = create!(Webhook::factory() { name: "Deploy bot", environment_id: Some(staging.id) }).await?;

    app.get(format!("/webhooks/{}", webhook.id))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Webhooks/Show")
        .equals("webhook.name", "Deploy bot")
        .equals("webhook.environment.key", "staging")
        .missing("webhook.secret")
        .equals("secret", webhook.secret.as_str());

    Ok(())
}

#[laravel::test]
async fn the_edit_form_has_the_webhook_environments_and_events(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    create!(Environment::factory() { key: "production" }).await?;
    let webhook = create!(Webhook::factory() { name: "Deploy bot" }).await?;

    app.get(format!("/webhooks/{}/edit", webhook.id))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Webhooks/Edit")
        .equals("webhook.name", "Deploy bot")
        .missing("webhook.secret")
        .equals("environments.0.key", "production")
        .equals("events", json!(["flags.published", "saved_group.updated"]));

    Ok(())
}

#[laravel::test]
async fn updating_records_what_changed_and_keeps_the_secret(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let staging = create!(Environment::factory() { key: "staging" }).await?;
    let webhook = create!(Webhook::factory() { name: "Deploy bot", url: "https://deploy.example.com/hooks" }).await?;
    let page = format!("/webhooks/{}", webhook.id);

    app.put(&page)
        .acting_as(&admin)
        .json(json!({
            "name": "Deploy bot",
            "url": "https://deploy.example.com/v2/hooks",
            "environment_id": staging.id,
            "events": ["flags.published", "saved_group.updated"],
            "enabled": false,
        }))
        .await
        .assert_redirect_to(&page);

    let saved = Webhook::find_or_fail(webhook.id).await?;
    assert_eq!(saved.url, "https://deploy.example.com/v2/hooks");
    assert_eq!(saved.environment_id, Some(staging.id));
    assert_eq!(*saved.events, WebhookEvent::ALL);
    assert!(!saved.enabled);
    assert_eq!(saved.secret.as_str(), webhook.secret.as_str());

    let event = last_event().await?;
    assert_eq!(event.action, "webhook.updated");
    assert_eq!(
        event.details,
        json!({
            "url": { "from": "https://deploy.example.com/hooks", "to": "https://deploy.example.com/v2/hooks" },
            "environment": { "from": null, "to": "staging" },
            "events": {
                "from": ["flags.published"],
                "to": ["flags.published", "saved_group.updated"],
            },
            "enabled": { "from": true, "to": false },
        })
    );

    app.put(&page)
        .acting_as(&admin)
        .json(json!({
            "name": "Deploy bot",
            "url": "http://deploy.example.com/hooks",
            "events": ["flags.published"],
        }))
        .await
        .assert_invalid(&["url"]);

    Ok(())
}

#[laravel::test]
async fn saving_without_changes_records_nothing(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let webhook = create!(Webhook::factory() { name: "Deploy bot", url: "https://deploy.example.com/hooks" }).await?;

    app.put(format!("/webhooks/{}", webhook.id))
        .acting_as(&admin)
        .json(deploy_bot("https://deploy.example.com/hooks", None))
        .await
        .assert_redirect();

    app.assert_database_count("audit_events", 0).await;

    Ok(())
}

#[laravel::test]
async fn rotating_replaces_the_secret_and_records_neither(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let webhook = create!(Webhook::factory() { name: "Deploy bot" }).await?;
    let page = format!("/webhooks/{}", webhook.id);

    app.put(format!("{page}/secret"))
        .acting_as(&admin)
        .await
        .assert_redirect_to(&page);

    let rotated = Webhook::find_or_fail(webhook.id).await?;
    assert!(is_secret(&rotated.secret));
    assert_ne!(rotated.secret.as_str(), webhook.secret.as_str());

    let event = last_event().await?;
    assert_eq!(event.action, "webhook.secret_rotated");
    assert_eq!(event.subject_label, "Deploy bot");
    assert_eq!(event.details, json!({}));

    let shown = app
        .put(format!("{page}/secret"))
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_ok()
        .assert_inertia()
        .component("Webhooks/Show")
        .flash("secret_rotated", true)
        .page()
        .props["secret"]
        .clone();
    let latest = Webhook::find_or_fail(webhook.id).await?;
    assert_eq!(shown, latest.secret.as_str());

    Ok(())
}

#[laravel::test]
async fn deleting_removes_the_webhook_and_records_it(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let webhook = create!(Webhook::factory() { name: "Deploy bot" }).await?;

    app.delete(format!("/webhooks/{}", webhook.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/webhooks");

    app.assert_database_count("webhooks", 0).await;
    let event = last_event().await?;
    assert_eq!(event.action, "webhook.deleted");
    assert_eq!(event.subject_id, webhook.id);
    assert_eq!(event.details, json!({}));

    Ok(())
}
