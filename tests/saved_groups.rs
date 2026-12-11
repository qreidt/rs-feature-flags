use app::models::{Condition, GroupKind, Operator, SavedGroup};
use app::seeders;
use laravel::db::Json;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_factory_makes_an_id_group(_app: Application) -> laravel::Result<()> {
    SavedGroup::factory().create().await?;

    let saved = SavedGroup::query().first_or_fail().await?;

    assert!(
        saved
            .key
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'),
        "{} isn't a slug",
        saved.key
    );
    assert!(!saved.name.is_empty());
    assert_eq!(saved.kind, GroupKind::Ids);
    assert_eq!(saved.attribute, "id");
    assert_eq!(saved.ids.len(), 3);
    assert!(saved.conditions.is_empty());

    Ok(())
}

#[laravel::test]
async fn saved_group_keys_are_unique(_app: Application) -> laravel::Result<()> {
    create!(SavedGroup::factory() { key: "beta-testers" }).await?;

    let duplicate = create!(SavedGroup::factory() { key: "beta-testers" }).await;

    assert!(duplicate.is_err());

    Ok(())
}

#[laravel::test]
async fn an_id_group_saves_and_loads(_app: Application) -> laravel::Result<()> {
    let ids = Json(vec!["acct_1".to_owned(), "acct_2".to_owned()]);
    let group = create!(SavedGroup::factory().ids() {
        key: "enterprise-accounts",
        attribute: "account_id",
        ids,
    })
    .await?;

    let saved = SavedGroup::find(group.id).await?.expect("the group was saved");

    assert_eq!(saved.kind, GroupKind::Ids);
    assert_eq!(saved.attribute, "account_id");
    assert_eq!(*saved.ids, ["acct_1", "acct_2"]);
    let json = serde_json::to_value(&saved)?;
    assert_eq!(json["kind"], "ids");
    assert_eq!(json["ids"], serde_json::json!(["acct_1", "acct_2"]));

    Ok(())
}

#[laravel::test]
async fn a_condition_group_saves_and_loads(_app: Application) -> laravel::Result<()> {
    let group = SavedGroup::factory().conditions().create().await?;

    let saved = SavedGroup::find(group.id).await?.expect("the group was saved");

    assert_eq!(saved.kind, GroupKind::Conditions);
    let conditions: &Vec<Condition> = &saved.conditions;
    assert_eq!(
        conditions,
        &[Condition::new("email", Operator::Contains, &["@example.com"])]
    );
    assert!(saved.ids.is_empty());
    let json = serde_json::to_value(&saved)?;
    assert_eq!(json["kind"], "conditions");
    assert_eq!(json["ids"], serde_json::json!([]));
    assert_eq!(json["conditions"][0]["operator"], "contains");

    Ok(())
}

#[laravel::test]
async fn the_seeder_adds_both_example_groups(app: Application) -> laravel::Result<()> {
    app.seed(seeders::saved_groups).await;

    let groups = SavedGroup::query().order_by(SavedGroup::key.asc()).get().await?;

    let keys: Vec<_> = groups.iter().map(|group| group.key.as_str()).collect();
    assert_eq!(keys, ["beta-testers", "internal-staff"]);

    let beta = &groups[0];
    assert_eq!(beta.name, "Beta testers");
    assert_eq!(beta.kind, GroupKind::Ids);
    assert_eq!(beta.attribute, "id");
    assert_eq!(*beta.ids, ["u_1", "u_2", "u_3", "u_4", "u_5"]);

    let staff = &groups[1];
    assert_eq!(staff.name, "Internal staff");
    assert_eq!(staff.kind, GroupKind::Conditions);
    assert_eq!(
        *staff.conditions,
        [Condition::new("email", Operator::Contains, &["@example.com"])]
    );

    Ok(())
}
