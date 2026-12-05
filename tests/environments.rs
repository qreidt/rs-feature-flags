use app::models::{Environment, User};
use app::seeders;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_factory_makes_an_environment(_app: Application) -> laravel::Result<()> {
    let created = Environment::factory().create().await?;

    let saved = Environment::query().first_or_fail().await?;

    assert_eq!(saved.key, created.key);
    assert_eq!(saved.description, created.description);
    assert!(saved.description.is_some());

    Ok(())
}

#[laravel::test]
async fn keys_are_unique(_app: Application) -> laravel::Result<()> {
    create!(Environment::factory() { key: "production" }).await?;

    let duplicate = create!(Environment::factory() { key: "production" }).await;

    assert!(duplicate.is_err());

    Ok(())
}

#[laravel::test]
async fn the_seeder_adds_three_environments_in_order(app: Application) -> laravel::Result<()> {
    app.seed(seeders::environments).await;

    let keys: Vec<_> = Environment::query()
        .order_by(Environment::id.asc())
        .get()
        .await?
        .into_iter()
        .map(|environment| environment.key)
        .collect();

    assert_eq!(keys, ["development", "staging", "production"]);

    Ok(())
}

async fn admin() -> laravel::Result<User> {
    User::factory().create().await
}

async fn find(key: &str) -> laravel::Result<Environment> {
    Environment::query()
        .filter(Environment::key.eq(key))
        .first_or_fail()
        .await
}

#[laravel::test]
async fn a_guest_is_sent_from_environments_to_sign_in(app: Application) {
    app.get("/environments")
        .await
        .assert_redirect_to("/login")
        .assert_guest();

    app.get("/environments/create")
        .await
        .assert_redirect_to("/login")
        .assert_guest();
}

#[laravel::test]
async fn environments_are_listed_oldest_first(app: Application) -> laravel::Result<()> {
    let user = admin().await?;

    for key in ["development", "staging", "production"] {
        create!(Environment::factory() { key }).await?;
    }

    app.get("/environments")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Environments/Index")
        .has_count("environments", 3)
        .equals("environments.0.key", "development")
        .equals("environments.1.key", "staging")
        .equals("environments.2.key", "production");

    Ok(())
}

#[laravel::test]
async fn an_empty_list_has_no_environments(app: Application) -> laravel::Result<()> {
    let user = admin().await?;

    app.get("/environments")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Environments/Index")
        .has_count("environments", 0);

    Ok(())
}

#[laravel::test]
async fn the_create_form_renders(app: Application) -> laravel::Result<()> {
    let user = admin().await?;

    app.get("/environments/create")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Environments/Create");

    Ok(())
}

#[laravel::test]
async fn creating_saves_and_returns_to_the_list(app: Application) -> laravel::Result<()> {
    let user = admin().await?;

    app.post("/environments")
        .acting_as(&user)
        .form([("key", "qa"), ("description", "Manual testing.")])
        .await
        .assert_redirect_to("/environments");

    let environment = find("qa").await?;
    assert_eq!(environment.description.as_deref(), Some("Manual testing."));

    Ok(())
}

#[laravel::test]
async fn an_empty_description_saves_as_null(app: Application) -> laravel::Result<()> {
    let user = admin().await?;

    app.post("/environments")
        .acting_as(&user)
        .form([("key", "qa"), ("description", "")])
        .await
        .assert_redirect_to("/environments");

    assert_eq!(find("qa").await?.description, None);

    Ok(())
}

#[laravel::test]
async fn bad_keys_are_rejected(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    create!(Environment::factory() { key: "taken" }).await?;

    let long = "a".repeat(65);
    let cases = [
        ("Staging", "lowercase letters"),
        ("1-env", "start with a letter"),
        ("has space", "lowercase letters"),
        ("create", "The key create is reserved."),
        ("taken", "already been taken"),
        ("", "required"),
        (long.as_str(), "64"),
    ];

    for (key, message) in cases {
        app.post("/environments")
            .acting_as(&user)
            .form([("key", key)])
            .await
            .assert_invalid(&["key"])
            .assert_invalid_messages(&[("key", message)]);
    }

    app.assert_database_count("environments", 1).await;

    Ok(())
}
