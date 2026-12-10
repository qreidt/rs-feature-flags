use app::actions::revisions;
use app::models::{Environment, Flag, FlagEnvironment, User};
use app::seeders;
use laravel::model::create;
use laravel::testing::prelude::*;

async fn admin() -> laravel::Result<User> {
    User::factory().create().await
}

#[laravel::test]
async fn the_factory_makes_an_on_row(_app: Application) -> laravel::Result<()> {
    let created = FlagEnvironment::factory().create().await?;

    let saved = FlagEnvironment::query().first_or_fail().await?;

    assert_eq!(saved.flag_id, created.flag_id);
    assert_eq!(saved.environment_id, created.environment_id);
    assert!(saved.enabled);

    Ok(())
}

#[laravel::test]
async fn a_flag_has_one_row_per_environment(_app: Application) -> laravel::Result<()> {
    let flag = Flag::factory().create().await?;
    let environment = Environment::factory().create().await?;

    create!(FlagEnvironment::factory() { flag: &flag, environment: &environment }).await?;

    let duplicate = create!(FlagEnvironment::factory() {
        flag: &flag,
        environment: &environment,
        enabled: false,
    })
    .await;

    assert!(duplicate.is_err());

    Ok(())
}

#[laravel::test]
async fn deleting_a_flag_removes_its_rows(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let flag = create!(Flag::factory() { key: "checkout-redesign" }).await?;
    let kept = Flag::factory().create().await?;

    FlagEnvironment::factory()
        .count(2)
        .for_(FlagEnvironment::flag, &flag)
        .create()
        .await?;
    FlagEnvironment::factory()
        .for_(FlagEnvironment::flag, &kept)
        .create()
        .await?;

    app.delete("/flags/checkout-redesign")
        .acting_as(&user)
        .await
        .assert_redirect_to("/flags");

    app.assert_database_count("flag_environments", 1).await;

    Ok(())
}

#[laravel::test]
async fn deleting_an_environment_removes_its_rows(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let staging = create!(Environment::factory() { key: "staging" }).await?;
    let kept = Environment::factory().create().await?;

    FlagEnvironment::factory()
        .count(2)
        .for_(FlagEnvironment::environment, &staging)
        .create()
        .await?;
    FlagEnvironment::factory()
        .for_(FlagEnvironment::environment, &kept)
        .create()
        .await?;

    app.delete("/environments/staging")
        .acting_as(&user)
        .await
        .assert_redirect_to("/environments");

    app.assert_database_count("flag_environments", 1).await;

    Ok(())
}

#[laravel::test]
async fn the_seeder_turns_checkout_redesign_on_in_development(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    let rows = FlagEnvironment::query()
        .with((FlagEnvironment::flag, FlagEnvironment::environment))
        .get()
        .await?;

    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].flag.key, "checkout-redesign");
    assert_eq!(rows[0].environment.key, "development");
    assert!(rows[0].enabled);

    Ok(())
}

#[laravel::test]
async fn the_flags_seeder_alone_turns_nothing_on(app: Application) -> laravel::Result<()> {
    app.seed(seeders::flags).await;

    app.assert_database_count("flags", 4).await;
    app.assert_database_count("flag_environments", 0).await;

    Ok(())
}

async fn environments(keys: &[&str]) -> laravel::Result<Vec<Environment>> {
    let mut created = Vec::new();
    for &key in keys {
        created.push(create!(Environment::factory() { key }).await?);
    }

    Ok(created)
}

/// The flag's rows as its page shows them: the draft's once one is open.
async fn rows_of(flag: &Flag) -> laravel::Result<Vec<FlagEnvironment>> {
    let current = revisions::current(&Flag::find_or_fail(flag.id).await?).await?;

    FlagEnvironment::query()
        .filter(FlagEnvironment::flag_revision_id.eq(current.id))
        .with(FlagEnvironment::environment)
        .order_by(FlagEnvironment::environment_id.asc())
        .get()
        .await
}

#[laravel::test]
async fn a_guest_is_sent_from_the_toggle_to_sign_in(app: Application) -> laravel::Result<()> {
    create!(Flag::factory() { key: "checkout-redesign" }).await?;
    environments(&["staging"]).await?;

    // As Inertia's router sends it: a JSON body on an HTML visit.
    app.put("/flags/checkout-redesign/environments/staging")
        .json(serde_json::json!({ "enabled": true }))
        .header("x-inertia", "true")
        .header("accept", "text/html, application/xhtml+xml")
        .await
        .assert_redirect_to("/login")
        .assert_guest();

    app.assert_database_count("flag_environments", 0).await;

    Ok(())
}

#[laravel::test]
async fn the_flag_page_lists_environments_and_states(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let flag = create!(Flag::factory() { key: "checkout-redesign" }).await?;
    let created = environments(&["development", "staging", "production"]).await?;
    let development = &created[0];
    create!(FlagEnvironment::factory() { flag: &flag, environment: development }).await?;

    app.get("/flags/checkout-redesign")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Flags/Show")
        .has_count("environments", 3)
        .equals("environments.0.key", "development")
        .equals("environments.2.key", "production")
        .has_count("live.flag_environments", 1)
        .equals("live.flag_environments.0.environment_id", development.id)
        .equals("live.flag_environments.0.enabled", true);

    Ok(())
}

#[laravel::test]
async fn turning_a_flag_on_saves_a_row(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let flag = create!(Flag::factory() { key: "checkout-redesign" }).await?;
    environments(&["staging"]).await?;

    app.put("/flags/checkout-redesign/environments/staging")
        .acting_as(&user)
        .json(serde_json::json!({ "enabled": true }))
        .await
        .assert_redirect_to("/flags/checkout-redesign");

    let rows = rows_of(&flag).await?;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].environment.key, "staging");
    assert!(rows[0].enabled);

    Ok(())
}

#[laravel::test]
async fn flipping_twice_leaves_one_row(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let flag = create!(Flag::factory() { key: "checkout-redesign" }).await?;
    environments(&["staging"]).await?;

    for enabled in [true, false] {
        app.put("/flags/checkout-redesign/environments/staging")
            .acting_as(&user)
            .json(serde_json::json!({ "enabled": enabled }))
            .await
            .assert_redirect_to("/flags/checkout-redesign");
    }

    let rows = rows_of(&flag).await?;
    assert_eq!(rows.len(), 1);
    assert!(!rows[0].enabled);

    Ok(())
}

#[laravel::test]
async fn other_environments_are_unchanged(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let flag = create!(Flag::factory() { key: "checkout-redesign" }).await?;
    let other = create!(Flag::factory() { key: "other" }).await?;
    let created = environments(&["development", "staging", "production"]).await?;
    create!(FlagEnvironment::factory() { flag: &flag, environment: &created[0] }).await?;

    app.put("/flags/checkout-redesign/environments/staging")
        .acting_as(&user)
        .json(serde_json::json!({ "enabled": true }))
        .await
        .assert_redirect_to("/flags/checkout-redesign");

    let states: Vec<_> = rows_of(&flag)
        .await?
        .into_iter()
        .map(|row| (row.environment.key.clone(), row.enabled))
        .collect();
    assert_eq!(states, [("development".to_owned(), true), ("staging".to_owned(), true)]);
    assert!(rows_of(&other).await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn enabled_is_required(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    create!(Flag::factory() { key: "checkout-redesign" }).await?;
    environments(&["staging"]).await?;

    app.put("/flags/checkout-redesign/environments/staging")
        .acting_as(&user)
        .json(serde_json::json!({}))
        .await
        .assert_invalid(&["enabled"]);

    app.assert_database_count("flag_environments", 0).await;

    Ok(())
}

#[laravel::test]
async fn unknown_keys_are_not_found(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    create!(Flag::factory() { key: "checkout-redesign" }).await?;
    environments(&["staging"]).await?;

    app.put("/flags/nope/environments/staging")
        .acting_as(&user)
        .json(serde_json::json!({ "enabled": true }))
        .await
        .assert_not_found();
    app.put("/flags/checkout-redesign/environments/nope")
        .acting_as(&user)
        .json(serde_json::json!({ "enabled": true }))
        .await
        .assert_not_found();

    app.assert_database_count("flag_environments", 0).await;

    Ok(())
}
