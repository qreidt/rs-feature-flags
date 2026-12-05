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
