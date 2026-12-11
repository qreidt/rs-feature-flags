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

#[laravel::test]
async fn a_guest_is_sent_from_the_edit_form_to_sign_in(app: Application) -> laravel::Result<()> {
    create!(Environment::factory() { key: "staging" }).await?;

    app.get("/environments/staging/edit")
        .await
        .assert_redirect_to("/login")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn the_edit_form_renders(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    create!(Environment::factory() {
        key: "staging",
        description: "Pre-release checks.",
    })
    .await?;

    app.get("/environments/staging/edit")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Environments/Edit")
        .equals("environment.key", "staging")
        .equals("environment.description", "Pre-release checks.");

    Ok(())
}

#[laravel::test]
async fn an_update_saves_the_description(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    create!(Environment::factory() { key: "staging" }).await?;

    app.put("/environments/staging")
        .acting_as(&user)
        .form([("description", "Release candidates.")])
        .await
        .assert_redirect_to("/environments");

    assert_eq!(
        find("staging").await?.description.as_deref(),
        Some("Release candidates.")
    );

    Ok(())
}

#[laravel::test]
async fn an_empty_description_clears_it(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    create!(Environment::factory() { key: "staging" }).await?;

    app.put("/environments/staging")
        .acting_as(&user)
        .form([("description", "")])
        .await
        .assert_redirect_to("/environments");

    assert_eq!(find("staging").await?.description, None);

    Ok(())
}

#[laravel::test]
async fn the_key_cannot_change(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    create!(Environment::factory() { key: "staging" }).await?;

    app.put("/environments/staging")
        .acting_as(&user)
        .form([("key", "renamed"), ("description", "Still staging.")])
        .await
        .assert_redirect_to("/environments");

    assert_eq!(find("staging").await?.description.as_deref(), Some("Still staging."));
    app.assert_database_missing("environments", serde_json::json!({ "key": "renamed" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn a_long_description_is_rejected(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let environment = create!(Environment::factory() { key: "staging" }).await?;

    let long = "a".repeat(1001);
    app.put("/environments/staging")
        .acting_as(&user)
        .form([("description", long.as_str())])
        .await
        .assert_invalid(&["description"]);

    assert_eq!(find("staging").await?.description, environment.description);

    Ok(())
}

#[laravel::test]
async fn delete_removes_the_environment(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    create!(Environment::factory() { key: "staging" }).await?;
    create!(Environment::factory() { key: "production" }).await?;

    app.delete("/environments/staging")
        .acting_as(&user)
        .await
        .assert_redirect_to("/environments");

    app.assert_database_missing("environments", serde_json::json!({ "key": "staging" }))
        .await;
    app.assert_database_count("environments", 1).await;

    Ok(())
}

#[laravel::test]
async fn unknown_keys_are_not_found_on_edit_update_and_delete(app: Application) -> laravel::Result<()> {
    let user = admin().await?;

    app.get("/environments/nope/edit")
        .acting_as(&user)
        .await
        .assert_not_found();
    app.put("/environments/nope")
        .acting_as(&user)
        .form([("description", "")])
        .await
        .assert_not_found();
    app.delete("/environments/nope")
        .acting_as(&user)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn the_seeder_protects_production_only(app: Application) -> laravel::Result<()> {
    app.seed(seeders::environments).await;

    for (key, protected) in [("development", false), ("staging", false), ("production", true)] {
        assert_eq!(find(key).await?.protected, protected, "{key}");
    }

    Ok(())
}

#[laravel::test]
async fn a_new_environment_is_unprotected(app: Application) -> laravel::Result<()> {
    let user = admin().await?;

    app.post("/environments")
        .acting_as(&user)
        .form([("key", "qa")])
        .await
        .assert_redirect_to("/environments");

    assert!(!find("qa").await?.protected);

    Ok(())
}

#[laravel::test]
async fn an_admin_creates_a_protected_environment(app: Application) -> laravel::Result<()> {
    let user = admin().await?;

    // A ticked switch sends `on`, as a checkbox does.
    app.post("/environments")
        .acting_as(&user)
        .form([("key", "qa"), ("protected", "on")])
        .await
        .assert_redirect_to("/environments");

    assert!(find("qa").await?.protected);

    Ok(())
}

#[laravel::test]
async fn an_admin_protects_and_unprotects_an_environment(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    create!(Environment::factory() { key: "staging" }).await?;

    app.put("/environments/staging")
        .acting_as(&user)
        .form([("description", ""), ("protected", "on")])
        .await
        .assert_redirect_to("/environments");
    assert!(find("staging").await?.protected);

    // An unticked switch sends nothing.
    app.put("/environments/staging")
        .acting_as(&user)
        .form([("description", "")])
        .await
        .assert_redirect_to("/environments");
    assert!(!find("staging").await?.protected);

    Ok(())
}

#[laravel::test]
async fn the_edit_form_gets_protected(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    create!(Environment::factory().protected() { key: "production" }).await?;

    app.get("/environments/production/edit")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("environment.protected", true);

    Ok(())
}

#[laravel::test]
async fn an_editor_cannot_protect_an_environment(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    create!(Environment::factory() { key: "staging" }).await?;

    app.put("/environments/staging")
        .acting_as(&editor)
        .form([("description", ""), ("protected", "on")])
        .await
        .assert_forbidden();

    assert!(!find("staging").await?.protected);

    Ok(())
}
