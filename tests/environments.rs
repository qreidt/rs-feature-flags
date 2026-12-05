use app::models::Environment;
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
