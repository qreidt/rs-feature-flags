use std::collections::HashSet;

use app::models::{ApiKey, Environment, User};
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

    let (key, secret) = ApiKey::issue(&production, "Checkout service").await?;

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
        let (_, secret) = ApiKey::issue(&production, "Worker").await?;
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

    ApiKey::issue(&production, "Checkout service").await?;
    let (key, secret) = ApiKey::issue(&production, "Search service").await?;
    ApiKey::issue(&production, "Billing service").await?;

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
    let (key, secret) = ApiKey::issue(&production, "Checkout service").await?;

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
    let (key, secret) = ApiKey::issue(&production, "Checkout service").await?;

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
    let (key, _) = ApiKey::issue(&production, "Checkout service").await?;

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

    ApiKey::issue(&staging, "Checkout service").await?;
    ApiKey::issue(&staging, "Search service").await?;
    ApiKey::issue(&kept, "Checkout service").await?;

    app.delete("/environments/staging")
        .acting_as(&user)
        .await
        .assert_redirect_to("/environments");

    app.assert_database_count("api_keys", 1).await;

    Ok(())
}
