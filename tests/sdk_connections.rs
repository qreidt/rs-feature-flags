use std::collections::HashSet;

use app::models::{Environment, SdkConnection, User};
use app::seeders;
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

async fn admin() -> laravel::Result<User> {
    User::factory().create().await
}

#[laravel::test]
async fn a_guest_is_sent_from_sdk_connections_to_sign_in(app: Application) -> laravel::Result<()> {
    let production = create!(Environment::factory() { key: "production" }).await?;

    app.get("/sdk-connections")
        .await
        .assert_redirect_to("/login")
        .assert_guest();

    app.get("/sdk-connections/create")
        .await
        .assert_redirect_to("/login")
        .assert_guest();

    let environment_id = production.id.to_string();
    app.post("/sdk-connections")
        .form([("name", "Web app"), ("environment_id", environment_id.as_str())])
        .await
        .assert_redirect_to("/login")
        .assert_guest();

    app.assert_database_count("sdk_connections", 0).await;

    Ok(())
}

#[laravel::test]
async fn connections_are_listed_oldest_first(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let development = create!(Environment::factory() { key: "development" }).await?;
    let production = create!(Environment::factory() { key: "production" }).await?;

    let web = create!(SdkConnection::factory() { name: "Web app", environment: &production }).await?;
    let example = create!(SdkConnection::factory() {
        name: "Example web app",
        environment: &development,
    })
    .await?;

    app.get("/sdk-connections")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("SdkConnections/Index")
        .has_count("connections", 2)
        .equals("connections.0.name", "Web app")
        .equals("connections.0.environment.key", "production")
        .equals("connections.0.client_key", web.client_key.as_str())
        .equals("connections.1.name", "Example web app")
        .equals("connections.1.environment.key", "development")
        .equals("connections.1.client_key", example.client_key.as_str());

    Ok(())
}

#[laravel::test]
async fn an_empty_list_has_no_connections(app: Application) -> laravel::Result<()> {
    let user = admin().await?;

    app.get("/sdk-connections")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("SdkConnections/Index")
        .has_count("connections", 0);

    Ok(())
}

#[laravel::test]
async fn the_create_form_lists_every_environment(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    app.seed(seeders::environments).await;

    app.get("/sdk-connections/create")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("SdkConnections/Create")
        .has_count("environments", 3)
        .equals("environments.0.key", "development")
        .equals("environments.1.key", "staging")
        .equals("environments.2.key", "production");

    Ok(())
}

#[laravel::test]
async fn creating_saves_and_returns_to_the_list(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let production = create!(Environment::factory() { key: "production" }).await?;

    let environment_id = production.id.to_string();
    app.post("/sdk-connections")
        .acting_as(&user)
        .form([("name", "iOS app"), ("environment_id", environment_id.as_str())])
        .await
        .assert_redirect_to("/sdk-connections");

    let saved = SdkConnection::query().first_or_fail().await?;
    assert_eq!(saved.name, "iOS app");
    assert_eq!(saved.environment_id, production.id);
    assert_client_key(&saved.client_key);

    Ok(())
}

#[laravel::test]
async fn a_key_sent_with_the_form_is_ignored(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let production = Environment::factory().create().await?;

    let environment_id = production.id.to_string();
    app.post("/sdk-connections")
        .acting_as(&user)
        .form([
            ("name", "iOS app"),
            ("environment_id", environment_id.as_str()),
            ("client_key", "sdk-chosenbyme0000"),
        ])
        .await
        .assert_redirect_to("/sdk-connections");

    let saved = SdkConnection::query().first_or_fail().await?;
    assert_ne!(saved.client_key, "sdk-chosenbyme0000");
    assert_client_key(&saved.client_key);

    Ok(())
}

#[laravel::test]
async fn bad_input_is_rejected(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let production = Environment::factory().create().await?;

    let known = production.id.to_string();
    let unknown = (production.id + 1).to_string();
    let long = "a".repeat(65);
    let cases = [
        ("", known.as_str(), "name", "The name field is required."),
        (long.as_str(), known.as_str(), "name", "64"),
        ("Web app", "", "environment_id", "The environment field is required."),
        (
            "Web app",
            unknown.as_str(),
            "environment_id",
            "The selected environment is invalid.",
        ),
    ];

    for (name, environment_id, field, message) in cases {
        app.post("/sdk-connections")
            .acting_as(&user)
            .form([("name", name), ("environment_id", environment_id)])
            .await
            .assert_invalid(&[field])
            .assert_invalid_messages(&[(field, message)]);
    }

    app.assert_database_count("sdk_connections", 0).await;

    Ok(())
}

#[laravel::test]
async fn the_seeder_adds_an_example_connection_on_development(app: Application) -> laravel::Result<()> {
    app.seed(seeders::environments).await;
    app.seed(seeders::sdk_connections).await;

    let connections = SdkConnection::query().with(SdkConnection::environment).get().await?;

    assert_eq!(connections.len(), 1);
    assert_eq!(connections[0].name, "Example web app");
    assert_eq!(connections[0].environment.key, "development");
    assert_client_key(&connections[0].client_key);

    Ok(())
}

#[laravel::test]
async fn the_sdk_connections_seeder_alone_adds_nothing(app: Application) -> laravel::Result<()> {
    app.seed(seeders::sdk_connections).await;

    app.assert_database_count("sdk_connections", 0).await;

    Ok(())
}
