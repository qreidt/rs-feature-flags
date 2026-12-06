use std::collections::HashSet;

use app::models::{Environment, SdkConnection, User};
use laravel::model::{create, update};
use laravel::testing::prelude::*;

fn assert_client_key(key: &str) {
    let random = key
        .strip_prefix("sdk-")
        .unwrap_or_else(|| panic!("{key} doesn't start with sdk-"));

    assert_eq!(random.len(), 16, "{key} doesn't end in 16 characters");
    assert!(
        random.chars().all(|c| c.is_ascii_alphanumeric()),
        "{key} has more than letters and digits"
    );
}

#[laravel::test]
async fn the_factory_makes_a_connection(_app: Application) -> laravel::Result<()> {
    let created = SdkConnection::factory().create().await?;

    let saved = SdkConnection::query().first_or_fail().await?;

    assert_eq!(saved.name, created.name);
    assert!(!saved.name.is_empty());
    assert_eq!(saved.environment_id, created.environment_id);
    assert_eq!(saved.client_key, created.client_key);
    assert_client_key(&saved.client_key);

    Ok(())
}

#[laravel::test]
async fn a_connection_created_directly_gets_a_key(_app: Application) -> laravel::Result<()> {
    let production = create!(Environment::factory() { key: "production" }).await?;

    let connection = create!(SdkConnection {
        name: "Web app",
        environment: &production,
    })
    .await?;

    assert_eq!(connection.name, "Web app");
    assert_eq!(connection.environment_id, production.id);
    assert_client_key(&connection.client_key);

    Ok(())
}

#[laravel::test]
async fn a_key_passed_in_is_replaced(_app: Application) -> laravel::Result<()> {
    create!(SdkConnection::factory() { client_key: "sdk-mine" }).await?;

    let saved = SdkConnection::query().first_or_fail().await?;

    assert_ne!(saved.client_key, "sdk-mine");
    assert_client_key(&saved.client_key);

    Ok(())
}

#[laravel::test]
async fn every_connection_gets_its_own_key(_app: Application) -> laravel::Result<()> {
    SdkConnection::factory().count(25).create().await?;

    let keys: HashSet<String> = SdkConnection::query()
        .get()
        .await?
        .into_iter()
        .map(|connection| connection.client_key)
        .collect();

    assert_eq!(keys.len(), 25);

    Ok(())
}

#[laravel::test]
async fn client_keys_are_unique(_app: Application) -> laravel::Result<()> {
    let first = SdkConnection::factory().create().await?;
    let mut second = SdkConnection::factory().create().await?;

    let client_key = first.client_key.clone();
    let duplicate = update!(second { client_key }).await;

    assert!(duplicate.is_err());

    Ok(())
}

#[laravel::test]
async fn an_environment_loads_its_connections(_app: Application) -> laravel::Result<()> {
    let production = create!(Environment::factory() { key: "production" }).await?;
    let staging = create!(Environment::factory() { key: "staging" }).await?;

    for name in ["Web app", "Mobile app"] {
        create!(SdkConnection::factory() { name, environment: &production }).await?;
    }
    create!(SdkConnection::factory() { name: "Staging app", environment: &staging }).await?;

    let names: Vec<String> = production
        .sdk_connections()
        .order_by(SdkConnection::id.asc())
        .get()
        .await?
        .into_iter()
        .map(|connection| connection.name)
        .collect();

    assert_eq!(names, ["Web app", "Mobile app"]);

    Ok(())
}

#[laravel::test]
async fn deleting_an_environment_deletes_its_connections(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let staging = create!(Environment::factory() { key: "staging" }).await?;
    let kept = Environment::factory().create().await?;

    SdkConnection::factory()
        .count(2)
        .for_(SdkConnection::environment, &staging)
        .create()
        .await?;
    SdkConnection::factory()
        .for_(SdkConnection::environment, &kept)
        .create()
        .await?;

    app.delete("/environments/staging")
        .acting_as(&user)
        .await
        .assert_redirect_to("/environments");

    app.assert_database_count("sdk_connections", 1).await;

    Ok(())
}
