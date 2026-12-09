use app::models::{Flag, Project};
use app::seeders;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_factory_makes_a_project(_app: Application) -> laravel::Result<()> {
    let created = Project::factory().create().await?;

    let saved = Project::query().first_or_fail().await?;

    assert_eq!(saved.key, created.key);
    assert!(
        saved
            .key
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'),
        "{} isn't a slug",
        saved.key
    );
    assert!(!saved.name.is_empty());
    assert!(saved.description.is_some());

    Ok(())
}

#[laravel::test]
async fn project_keys_are_unique(_app: Application) -> laravel::Result<()> {
    create!(Project::factory() { key: "checkout" }).await?;

    let duplicate = create!(Project::factory() { key: "checkout" }).await;

    assert!(duplicate.is_err());

    Ok(())
}

#[laravel::test]
async fn a_flag_may_have_no_project(_app: Application) -> laravel::Result<()> {
    let flag = Flag::factory().create().await?;

    let saved = Flag::query().with(Flag::project).first_or_fail().await?;

    assert_eq!(saved.id, flag.id);
    assert_eq!(saved.project_id, None);
    assert!(saved.project.is_none());

    Ok(())
}

#[laravel::test]
async fn a_project_has_flags_and_a_flag_its_project(_app: Application) -> laravel::Result<()> {
    let checkout = create!(Project::factory() { key: "checkout" }).await?;
    let redesign = create!(Flag::factory() { project_id: Some(checkout.id) }).await?;
    Flag::factory().create().await?;

    let project = Project::query().with(Project::flags).first_or_fail().await?;
    let flag = Flag::query()
        .with(Flag::project)
        .filter(Flag::id.eq(redesign.id))
        .first_or_fail()
        .await?;

    assert_eq!(
        project.flags.iter().map(|flag| flag.id).collect::<Vec<_>>(),
        [redesign.id]
    );
    assert_eq!(
        flag.project.as_ref().map(|project| project.key.as_str()),
        Some("checkout")
    );

    Ok(())
}

#[laravel::test]
async fn unloaded_relationships_stay_out_of_the_json(_app: Application) -> laravel::Result<()> {
    let project = Project::factory().create().await?;
    let flag = create!(Flag::factory() { project_id: Some(project.id) }).await?;

    let project = serde_json::to_value(&project)?;
    let flag = serde_json::to_value(&flag)?;

    assert!(project.get("flags").is_none(), "{project}");
    assert!(flag.get("project").is_none(), "{flag}");
    assert_eq!(flag["project_id"], project["id"]);

    Ok(())
}

#[laravel::test]
async fn a_project_with_flags_cant_be_deleted(_app: Application) -> laravel::Result<()> {
    let used = Project::factory().create().await?;
    let flag = create!(Flag::factory() { project_id: Some(used.id) }).await?;
    let empty = Project::factory().create().await?;

    assert!(used.clone().delete().await.is_err());
    assert!(Project::find(used.id).await?.is_some());
    assert!(Flag::find(flag.id).await?.is_some());

    empty.clone().delete().await?;
    assert!(Project::find(empty.id).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn the_seeder_puts_checkout_redesign_in_checkout(app: Application) -> laravel::Result<()> {
    app.seed(seeders::projects).await;
    app.seed(seeders::flags).await;

    let checkout = Project::query()
        .with(Project::flags)
        .filter(Project::key.eq("checkout"))
        .first_or_fail()
        .await?;

    assert_eq!(checkout.name, "Checkout");
    assert_eq!(checkout.description.as_deref(), Some("Cart, payment and order pages."));
    let keys: Vec<_> = checkout.flags.iter().map(|flag| flag.key.as_str()).collect();
    assert_eq!(keys, ["checkout-redesign"]);

    Ok(())
}

#[laravel::test]
async fn the_flags_seeder_works_alone(app: Application) -> laravel::Result<()> {
    app.seed(seeders::flags).await;

    let redesign = Flag::query()
        .filter(Flag::key.eq("checkout-redesign"))
        .first_or_fail()
        .await?;

    assert_eq!(redesign.project_id, None);

    Ok(())
}
