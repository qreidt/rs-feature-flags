use std::collections::HashSet;

use app::models::{ApiKey, Environment, Project, User};
use app::seeders;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use sha2::{Digest, Sha256};

fn sha256(text: &str) -> String {
    hex::encode(Sha256::digest(text))
}

fn assert_secret(secret: &str) {
    let random = secret
        .strip_prefix("sk_")
        .unwrap_or_else(|| panic!("{secret} doesn't start with sk_"));

    assert_eq!(random.len(), 40, "{secret} doesn't end in 40 characters");
    assert!(
        random.chars().all(|c| c.is_ascii_alphanumeric()),
        "{secret} has more than letters and digits"
    );
}

fn assert_hash(hash: &str) {
    assert_eq!(hash.len(), 64, "{hash} isn't 64 characters");
    assert!(
        hash.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f')),
        "{hash} isn't lowercase hex"
    );
}

#[laravel::test]
async fn issue_returns_the_secret_and_stores_its_hash(_app: Application) -> laravel::Result<()> {
    let production = create!(Environment::factory() { key: "production" }).await?;

    let (key, secret) = ApiKey::issue(&production, None, "Checkout service").await?;

    assert_eq!(secret.len(), 43);
    assert_secret(&secret);

    let saved = ApiKey::query().first_or_fail().await?;

    assert_eq!(saved.id, key.id);
    assert_eq!(saved.name, "Checkout service");
    assert_eq!(saved.environment_id, production.id);
    assert_eq!(saved.prefix, secret[..8]);
    assert_eq!(saved.secret_hash, sha256(&secret));
    assert_ne!(saved.secret_hash, secret);

    Ok(())
}

#[laravel::test]
async fn every_issued_key_gets_its_own_secret(_app: Application) -> laravel::Result<()> {
    let production = Environment::factory().create().await?;

    let mut secrets = HashSet::new();
    for _ in 0..25 {
        let (_, secret) = ApiKey::issue(&production, None, "Worker").await?;
        secrets.insert(secret);
    }

    let hashes: HashSet<String> = ApiKey::query()
        .get()
        .await?
        .into_iter()
        .map(|key| key.secret_hash)
        .collect();

    assert_eq!(secrets.len(), 25);
    assert_eq!(hashes.len(), 25);

    Ok(())
}

#[laravel::test]
async fn find_by_secret_finds_the_key(_app: Application) -> laravel::Result<()> {
    let production = Environment::factory().create().await?;

    ApiKey::issue(&production, None, "Checkout service").await?;
    let (key, secret) = ApiKey::issue(&production, None, "Search service").await?;
    ApiKey::issue(&production, None, "Billing service").await?;

    let found = ApiKey::find_by_secret(&secret)
        .await?
        .expect("the secret finds its key");

    assert_eq!(found.id, key.id);
    assert_eq!(found.name, "Search service");

    Ok(())
}

#[laravel::test]
async fn find_by_secret_finds_nothing_for_other_text(_app: Application) -> laravel::Result<()> {
    let production = Environment::factory().create().await?;
    let (key, secret) = ApiKey::issue(&production, None, "Checkout service").await?;

    let changed = format!("{}{}", &secret[..42], if secret.ends_with('a') { 'b' } else { 'a' });
    let others = [
        "sk_0000000000000000000000000000000000000000",
        key.prefix.as_str(),
        key.secret_hash.as_str(),
        changed.as_str(),
        "",
    ];

    for other in others {
        assert!(ApiKey::find_by_secret(other).await?.is_none(), "{other:?} found a key");
    }

    Ok(())
}

#[laravel::test]
async fn a_deleted_key_is_no_longer_found(_app: Application) -> laravel::Result<()> {
    let production = Environment::factory().create().await?;
    let (key, secret) = ApiKey::issue(&production, None, "Checkout service").await?;

    key.delete().await?;

    assert!(ApiKey::find_by_secret(&secret).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn the_factory_makes_a_key(_app: Application) -> laravel::Result<()> {
    let created = ApiKey::factory().create().await?;

    let saved = ApiKey::query().first_or_fail().await?;

    assert!(!saved.name.is_empty());
    assert_eq!(saved.environment_id, created.environment_id);
    assert_eq!(saved.prefix.len(), 8);
    assert!(saved.prefix.starts_with("sk_"));
    assert_hash(&saved.secret_hash);

    Ok(())
}

#[laravel::test]
async fn secret_hashes_are_unique(_app: Application) -> laravel::Result<()> {
    let first = ApiKey::factory().create().await?;
    let mut second = ApiKey::factory().create().await?;

    let secret_hash = first.secret_hash.clone();
    let duplicate = update!(second { secret_hash }).await;

    assert!(duplicate.is_err());

    Ok(())
}

#[laravel::test]
async fn the_json_has_no_secret_hash(_app: Application) -> laravel::Result<()> {
    let production = Environment::factory().create().await?;
    let (key, _) = ApiKey::issue(&production, None, "Checkout service").await?;

    let json = serde_json::to_value(&key).expect("a key serializes");

    assert_eq!(json["name"], "Checkout service");
    assert_eq!(json["prefix"], key.prefix);
    assert!(json.get("secret_hash").is_none(), "{json}");

    Ok(())
}

#[laravel::test]
async fn deleting_an_environment_deletes_its_keys(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let staging = create!(Environment::factory() { key: "staging" }).await?;
    let kept = Environment::factory().create().await?;

    ApiKey::issue(&staging, None, "Checkout service").await?;
    ApiKey::issue(&staging, None, "Search service").await?;
    ApiKey::issue(&kept, None, "Checkout service").await?;

    app.delete("/environments/staging")
        .acting_as(&user)
        .await
        .assert_redirect_to("/environments");

    app.assert_database_count("api_keys", 1).await;

    Ok(())
}

async fn admin() -> laravel::Result<User> {
    User::factory().create().await
}

#[laravel::test]
async fn a_guest_is_sent_from_api_keys_to_sign_in(app: Application) -> laravel::Result<()> {
    let production = create!(Environment::factory() { key: "production" }).await?;
    let (key, _) = ApiKey::issue(&production, None, "Checkout service").await?;

    app.get("/api-keys").await.assert_redirect_to("/login").assert_guest();

    app.get("/api-keys/create")
        .await
        .assert_redirect_to("/login")
        .assert_guest();

    let environment_id = production.id.to_string();
    app.post("/api-keys")
        .form([("name", "Search service"), ("environment_id", environment_id.as_str())])
        .await
        .assert_redirect_to("/login")
        .assert_guest();

    app.delete(format!("/api-keys/{}", key.id))
        .await
        .assert_redirect_to("/login")
        .assert_guest();

    app.assert_database_count("api_keys", 1).await;

    Ok(())
}

#[laravel::test]
async fn keys_are_listed_newest_first_without_secrets(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let staging = create!(Environment::factory() { key: "staging" }).await?;
    let production = create!(Environment::factory() { key: "production" }).await?;

    let (older, _) = ApiKey::issue(&staging, None, "Billing worker").await?;
    let (newer, _) = ApiKey::issue(&production, None, "Checkout service").await?;

    app.get("/api-keys")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("ApiKeys/Index")
        .has_count("keys", 2)
        .equals("keys.0.name", "Checkout service")
        .equals("keys.0.environment.key", "production")
        .equals("keys.0.prefix", newer.prefix.as_str())
        .equals("keys.1.name", "Billing worker")
        .equals("keys.1.environment.key", "staging")
        .equals("keys.1.prefix", older.prefix.as_str())
        .each("keys", |key| key.missing("secret_hash").missing("secret").etc())
        .missing_flash("issued_key");

    Ok(())
}

#[laravel::test]
async fn an_empty_list_has_no_keys(app: Application) -> laravel::Result<()> {
    let user = admin().await?;

    app.get("/api-keys")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("ApiKeys/Index")
        .has_count("keys", 0);

    Ok(())
}

#[laravel::test]
async fn the_create_form_lists_every_environment(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    app.seed(seeders::environments).await;

    app.get("/api-keys/create")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("ApiKeys/Create")
        .has_count("environments", 3)
        .equals("environments.0.key", "development")
        .equals("environments.1.key", "staging")
        .equals("environments.2.key", "production");

    Ok(())
}

#[laravel::test]
async fn creating_a_key_shows_its_secret_once(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let production = create!(Environment::factory() { key: "production" }).await?;

    let environment_id = production.id.to_string();
    let form = [
        ("name", "Checkout service"),
        ("environment_id", environment_id.as_str()),
    ];

    app.post("/api-keys")
        .acting_as(&user)
        .form(form)
        .await
        .assert_redirect_to("/api-keys");

    let page = app
        .post("/api-keys")
        .acting_as(&user)
        .form([("name", "Search service"), ("environment_id", environment_id.as_str())])
        .follow_redirects()
        .await
        .assert_ok()
        .assert_inertia();

    page.component("ApiKeys/Index")
        .has_count("keys", 2)
        .equals("keys.0.name", "Search service")
        .flash("issued_key.name", "Search service");

    let secret = page.page().flash["issued_key"]["secret"]
        .as_str()
        .expect("the flash has the secret")
        .to_owned();
    assert_secret(&secret);

    let found = ApiKey::find_by_secret(&secret)
        .await?
        .expect("the flashed secret finds the key");
    assert_eq!(found.name, "Search service");
    assert_eq!(found.environment_id, production.id);

    page.reload()
        .await
        .component("ApiKeys/Index")
        .has_count("keys", 2)
        .missing_flash("issued_key");

    Ok(())
}

#[laravel::test]
async fn bad_input_is_rejected(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let production = Environment::factory().create().await?;

    let known = production.id.to_string();
    let unknown = (production.id + 1).to_string();
    let long = "a".repeat(101);
    let cases = [
        ("", known.as_str(), "name", "The name field is required."),
        (long.as_str(), known.as_str(), "name", "100"),
        (
            "Checkout service",
            "",
            "environment_id",
            "The environment field is required.",
        ),
        (
            "Checkout service",
            unknown.as_str(),
            "environment_id",
            "The selected environment is invalid.",
        ),
    ];

    for (name, environment_id, field, message) in cases {
        app.post("/api-keys")
            .acting_as(&user)
            .form([("name", name), ("environment_id", environment_id)])
            .await
            .assert_invalid(&[field])
            .assert_invalid_messages(&[(field, message)]);
    }

    app.assert_database_count("api_keys", 0).await;

    Ok(())
}

#[laravel::test]
async fn deleting_a_key_revokes_it(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let production = Environment::factory().create().await?;
    let (deleted, deleted_secret) = ApiKey::issue(&production, None, "Checkout service").await?;
    let (kept, kept_secret) = ApiKey::issue(&production, None, "Search service").await?;

    app.delete(format!("/api-keys/{}", deleted.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/api-keys");

    assert!(ApiKey::find_by_secret(&deleted_secret).await?.is_none());
    let found = ApiKey::find_by_secret(&kept_secret)
        .await?
        .expect("the other key still works");
    assert_eq!(found.id, kept.id);

    Ok(())
}

#[laravel::test]
async fn deleting_an_unknown_key_is_not_found(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let key = ApiKey::factory().create().await?;

    app.delete(format!("/api-keys/{}", key.id + 1))
        .acting_as(&user)
        .await
        .assert_not_found();

    app.assert_database_count("api_keys", 1).await;

    Ok(())
}

#[laravel::test]
async fn the_list_has_the_app_url_for_its_curl_call(app: Application) -> laravel::Result<()> {
    let user = admin().await?;

    app.get("/api-keys")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("ApiKeys/Index")
        .equals("app_url", laravel::config().app.url.as_str());

    Ok(())
}

#[laravel::test]
async fn issue_keeps_the_project(_app: Application) -> laravel::Result<()> {
    let production = Environment::factory().create().await?;
    let checkout = create!(Project::factory() { key: "checkout" }).await?;

    let (scoped, _) = ApiKey::issue(&production, Some(&checkout), "Checkout service").await?;
    let (everything, _) = ApiKey::issue(&production, None, "Platform service").await?;

    assert_eq!(scoped.project_id, Some(checkout.id));
    assert_eq!(everything.project_id, None);

    Ok(())
}

#[laravel::test]
async fn the_key_create_form_lists_projects_by_name(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    create!(Project::factory() { key: "search", name: "Search" }).await?;
    create!(Project::factory() { key: "checkout", name: "Checkout" }).await?;

    app.get("/api-keys/create")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("projects", 2)
        .equals("projects.0.key", "checkout")
        .equals("projects.1.key", "search");

    Ok(())
}

#[laravel::test]
async fn a_key_saves_with_a_project_or_for_all(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let production = Environment::factory().create().await?;
    let checkout = create!(Project::factory() { key: "checkout", name: "Checkout" }).await?;

    let environment_id = production.id.to_string();
    let project_id = checkout.id.to_string();
    for (name, project) in [("Checkout service", project_id.as_str()), ("Platform service", "")] {
        app.post("/api-keys")
            .acting_as(&user)
            .form([
                ("name", name),
                ("environment_id", environment_id.as_str()),
                ("project_id", project),
            ])
            .await
            .assert_redirect_to("/api-keys");
    }

    let scoped = ApiKey::first_where(ApiKey::name.eq("Checkout service"))
        .await?
        .expect("saved");
    let everything = ApiKey::first_where(ApiKey::name.eq("Platform service"))
        .await?
        .expect("saved");
    assert_eq!(scoped.project_id, Some(checkout.id));
    assert_eq!(everything.project_id, None);

    app.get("/api-keys")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("keys.0.project", serde_json::Value::Null)
        .equals("keys.1.project.name", "Checkout");

    Ok(())
}

#[laravel::test]
async fn an_unknown_project_is_rejected_for_a_key(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let production = Environment::factory().create().await?;

    let environment_id = production.id.to_string();
    app.post("/api-keys")
        .acting_as(&user)
        .form([
            ("name", "Checkout service"),
            ("environment_id", environment_id.as_str()),
            ("project_id", "999999"),
        ])
        .await
        .assert_invalid_messages(&[("project_id", "Choose a project from the list.")]);

    app.assert_database_count("api_keys", 0).await;

    Ok(())
}
