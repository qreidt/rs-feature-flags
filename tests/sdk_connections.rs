use std::collections::HashSet;

use app::models::{Environment, Project, SdkConnection, User};
use app::seeders;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use laravel::url;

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
async fn creating_saves_and_opens_the_connection(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let production = create!(Environment::factory() { key: "production" }).await?;

    let environment_id = production.id.to_string();
    let response = app
        .post("/sdk-connections")
        .acting_as(&user)
        .form([("name", "iOS app"), ("environment_id", environment_id.as_str())])
        .await;

    let saved = SdkConnection::query().first_or_fail().await?;
    response.assert_redirect_to(format!("/sdk-connections/{}", saved.id));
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
        .assert_redirect();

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

#[laravel::test]
async fn a_guest_is_sent_from_a_connection_to_sign_in(app: Application) -> laravel::Result<()> {
    let connection = create!(SdkConnection::factory() { name: "Web app" }).await?;
    let path = format!("/sdk-connections/{}", connection.id);

    app.get(&path).await.assert_redirect_to("/login").assert_guest();
    app.get(format!("{path}/edit"))
        .await
        .assert_redirect_to("/login")
        .assert_guest();
    app.put(&path)
        .form([("name", "Renamed")])
        .await
        .assert_redirect_to("/login")
        .assert_guest();
    app.delete(&path).await.assert_redirect_to("/login").assert_guest();

    let saved = SdkConnection::query().first_or_fail().await?;
    assert_eq!(saved.name, "Web app");

    Ok(())
}

#[laravel::test]
async fn the_connection_page_shows_its_key(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let production = create!(Environment::factory() { key: "production" }).await?;
    let connection = create!(SdkConnection::factory() { name: "Web app", environment: &production }).await?;

    app.get(format!("/sdk-connections/{}", connection.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("SdkConnections/Show")
        .equals("connection.name", "Web app")
        .equals("connection.client_key", connection.client_key.as_str())
        .equals("connection.environment.key", "production");

    Ok(())
}

#[laravel::test]
async fn the_connection_page_shows_its_endpoint(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let connection = SdkConnection::factory().create().await?;

    app.get(format!("/sdk-connections/{}", connection.id))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("endpoint", url::to(&format!("/api/sdk/{}", connection.client_key)));

    Ok(())
}

#[laravel::test]
async fn the_connection_page_shows_its_stream(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let connection = SdkConnection::factory().create().await?;

    app.get(format!("/sdk-connections/{}", connection.id))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals(
            "stream_endpoint",
            url::to(&format!("/api/sdk/{}/stream", connection.client_key)),
        );

    Ok(())
}

#[laravel::test]
async fn the_connection_page_has_the_app_url_for_its_snippet(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let connection = SdkConnection::factory().create().await?;

    app.get(format!("/sdk-connections/{}", connection.id))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("app_url", laravel::config().app.url.as_str());

    Ok(())
}

#[laravel::test]
async fn unknown_ids_are_not_found(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    SdkConnection::factory().create().await?;

    for id in ["999999", "abc"] {
        let path = format!("/sdk-connections/{id}");

        app.get(&path).acting_as(&user).await.assert_not_found();
        app.get(format!("{path}/edit"))
            .acting_as(&user)
            .await
            .assert_not_found();
        app.put(&path)
            .acting_as(&user)
            .form([("name", "Renamed")])
            .await
            .assert_not_found();
        app.delete(&path).acting_as(&user).await.assert_not_found();
    }

    app.assert_database_count("sdk_connections", 1).await;

    Ok(())
}

#[laravel::test]
async fn the_edit_form_renders(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let production = create!(Environment::factory() { key: "production" }).await?;
    let connection = create!(SdkConnection::factory() { name: "Web app", environment: &production }).await?;

    app.get(format!("/sdk-connections/{}/edit", connection.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("SdkConnections/Edit")
        .equals("connection.name", "Web app")
        .equals("connection.client_key", connection.client_key.as_str())
        .equals("connection.environment.key", "production");

    Ok(())
}

#[laravel::test]
async fn renaming_keeps_the_key_and_environment(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let connection = create!(SdkConnection::factory() { name: "Web app" }).await?;
    let path = format!("/sdk-connections/{}", connection.id);

    app.put(&path)
        .acting_as(&user)
        .form([("name", "Marketing site")])
        .await
        .assert_redirect_to(&path);

    let saved = SdkConnection::query().first_or_fail().await?;
    assert_eq!(saved.name, "Marketing site");
    assert_eq!(saved.client_key, connection.client_key);
    assert_eq!(saved.environment_id, connection.environment_id);

    Ok(())
}

#[laravel::test]
async fn an_update_ignores_the_environment_and_key(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let connection = create!(SdkConnection::factory() { name: "Web app" }).await?;
    let other = Environment::factory().create().await?;

    let other_id = other.id.to_string();
    app.put(format!("/sdk-connections/{}", connection.id))
        .acting_as(&user)
        .form([
            ("name", "Web app"),
            ("environment_id", other_id.as_str()),
            ("client_key", "sdk-chosenbyme0000"),
        ])
        .await
        .assert_redirect();

    let saved = SdkConnection::query().first_or_fail().await?;
    assert_eq!(saved.client_key, connection.client_key);
    assert_eq!(saved.environment_id, connection.environment_id);

    Ok(())
}

#[laravel::test]
async fn a_bad_name_is_rejected_on_update(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let connection = create!(SdkConnection::factory() { name: "Web app" }).await?;

    let long = "a".repeat(65);
    for (name, message) in [("", "The name field is required."), (long.as_str(), "64")] {
        app.put(format!("/sdk-connections/{}", connection.id))
            .acting_as(&user)
            .form([("name", name)])
            .await
            .assert_invalid(&["name"])
            .assert_invalid_messages(&[("name", message)]);
    }

    let saved = SdkConnection::query().first_or_fail().await?;
    assert_eq!(saved.name, "Web app");

    Ok(())
}

#[laravel::test]
async fn delete_removes_the_connection(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let gone = create!(SdkConnection::factory() { name: "Old app" }).await?;
    create!(SdkConnection::factory() { name: "Web app" }).await?;

    app.delete(format!("/sdk-connections/{}", gone.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/sdk-connections");

    app.assert_model_missing(&gone).await;
    app.assert_database_count("sdk_connections", 1).await;

    Ok(())
}

#[laravel::test]
async fn the_create_form_lists_projects_by_name(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    create!(Project::factory() { key: "search", name: "Search" }).await?;
    create!(Project::factory() { key: "checkout", name: "Checkout" }).await?;

    app.get("/sdk-connections/create")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("projects", 2)
        .equals("projects.0.key", "checkout")
        .equals("projects.1.key", "search");

    Ok(())
}

#[laravel::test]
async fn a_connection_saves_with_a_project_or_for_all(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let production = Environment::factory().create().await?;
    let checkout = create!(Project::factory() { key: "checkout" }).await?;

    let environment_id = production.id.to_string();
    let project_id = checkout.id.to_string();
    for (name, project) in [("Checkout web", project_id.as_str()), ("Main web", "")] {
        app.post("/sdk-connections")
            .acting_as(&user)
            .form([
                ("name", name),
                ("environment_id", environment_id.as_str()),
                ("project_id", project),
            ])
            .await
            .assert_redirect();
    }

    let scoped = SdkConnection::first_where(SdkConnection::name.eq("Checkout web"))
        .await?
        .expect("saved");
    let everything = SdkConnection::first_where(SdkConnection::name.eq("Main web"))
        .await?
        .expect("saved");
    assert_eq!(scoped.project_id, Some(checkout.id));
    assert_eq!(everything.project_id, None);

    Ok(())
}

#[laravel::test]
async fn an_unknown_project_is_rejected(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let production = Environment::factory().create().await?;

    let environment_id = production.id.to_string();
    app.post("/sdk-connections")
        .acting_as(&user)
        .form([
            ("name", "Web app"),
            ("environment_id", environment_id.as_str()),
            ("project_id", "999999"),
        ])
        .await
        .assert_invalid_messages(&[("project_id", "Choose a project from the list.")]);

    app.assert_database_count("sdk_connections", 0).await;

    Ok(())
}

#[laravel::test]
async fn an_update_ignores_the_project(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let checkout = create!(Project::factory() { key: "checkout" }).await?;
    let search = create!(Project::factory() { key: "search" }).await?;
    let scoped = create!(SdkConnection::factory() { name: "Checkout web", project_id: Some(checkout.id) }).await?;
    let everything = create!(SdkConnection::factory() { name: "Main web" }).await?;

    let search_id = search.id.to_string();
    for connection in [&scoped, &everything] {
        app.put(format!("/sdk-connections/{}", connection.id))
            .acting_as(&user)
            .form([("name", connection.name.as_str()), ("project_id", search_id.as_str())])
            .await
            .assert_redirect();
    }

    assert_eq!(
        SdkConnection::find_or_fail(scoped.id).await?.project_id,
        Some(checkout.id)
    );
    assert_eq!(SdkConnection::find_or_fail(everything.id).await?.project_id, None);

    Ok(())
}

#[laravel::test]
async fn the_list_page_and_edit_form_carry_the_project(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let checkout = create!(Project::factory() { key: "checkout", name: "Checkout" }).await?;
    let scoped = create!(SdkConnection::factory() { name: "Checkout web", project_id: Some(checkout.id) }).await?;
    create!(SdkConnection::factory() { name: "Main web" }).await?;

    app.get("/sdk-connections")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("connections.0.project.name", "Checkout")
        .equals("connections.1.project", serde_json::Value::Null);

    for path in [
        format!("/sdk-connections/{}", scoped.id),
        format!("/sdk-connections/{}/edit", scoped.id),
    ] {
        app.get(path)
            .acting_as(&user)
            .await
            .assert_inertia()
            .equals("connection.project.key", "checkout");
    }

    Ok(())
}
