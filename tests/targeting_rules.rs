use app::models::{Condition, Environment, Flag, FlagEnvironment, Operator, TargetingRule, User};
use laravel::db::Json;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

async fn admin() -> laravel::Result<User> {
    User::factory().create().await
}

#[laravel::test]
async fn the_factory_makes_a_rule(_app: Application) -> laravel::Result<()> {
    let created = TargetingRule::factory().create().await?;

    let saved = TargetingRule::query().first_or_fail().await?;

    assert_eq!(saved.flag_environment_id, created.flag_environment_id);
    assert_eq!(
        saved.conditions.0,
        vec![Condition::new("country", Operator::Equals, &["BR"])]
    );
    assert_eq!(saved.value, json!(true));

    Ok(())
}

#[laravel::test]
async fn conditions_come_back_unchanged(_app: Application) -> laravel::Result<()> {
    let every_operator = vec![
        Condition::new("country", Operator::Equals, &["BR"]),
        Condition::new("plan", Operator::NotEquals, &["free"]),
        Condition::new("country", Operator::In, &["BR", "PT", "AO"]),
        Condition::new("country", Operator::NotIn, &["US"]),
        Condition::new("email", Operator::Contains, &["@acme.com"]),
        Condition::new("age", Operator::GreaterThan, &["17"]),
        Condition::new("seats", Operator::GreaterThanOrEqual, &["10"]),
        Condition::new("build", Operator::LessThan, &["420"]),
        Condition::new("score", Operator::LessThanOrEqual, &["2.5"]),
    ];
    let conditions = Json(every_operator.clone());

    create!(TargetingRule::factory() { conditions }).await?;

    let saved = TargetingRule::query().first_or_fail().await?;

    assert_eq!(saved.conditions.0, every_operator);

    Ok(())
}

#[laravel::test]
async fn a_rule_serializes_its_conditions_as_a_list(_app: Application) -> laravel::Result<()> {
    let conditions = Json(vec![Condition::new("seats", Operator::GreaterThanOrEqual, &["10"])]);
    let rule = create!(TargetingRule::factory() { conditions }).await?;

    let serialized = serde_json::to_value(&rule)?;

    assert_eq!(
        serialized["conditions"],
        json!([{ "attribute": "seats", "operator": "greater_than_or_equal", "values": ["10"] }])
    );

    Ok(())
}

#[laravel::test]
async fn rules_load_in_position_order(_app: Application) -> laravel::Result<()> {
    let row = FlagEnvironment::factory().create().await?;
    let other = FlagEnvironment::factory().create().await?;

    for position in [3, 1, 2] {
        create!(TargetingRule::factory() { flag_environment: &row, position }).await?;
    }
    create!(TargetingRule::factory() { flag_environment: &other, position: 0 }).await?;

    let rules = row
        .targeting_rules()
        .order_by(TargetingRule::position.asc())
        .order_by(TargetingRule::id.asc())
        .get()
        .await?;

    let positions: Vec<i32> = rules.iter().map(|rule| rule.position).collect();
    assert_eq!(positions, [1, 2, 3]);

    Ok(())
}

#[laravel::test]
async fn deleting_a_flag_removes_its_rules(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let flag = create!(Flag::factory() { key: "checkout-redesign" }).await?;
    let kept = Flag::factory().create().await?;

    let row = create!(FlagEnvironment::factory() { flag: &flag }).await?;
    let kept_row = create!(FlagEnvironment::factory() { flag: &kept }).await?;
    TargetingRule::factory()
        .count(2)
        .for_(TargetingRule::flag_environment, &row)
        .create()
        .await?;
    create!(TargetingRule::factory() { flag_environment: &kept_row }).await?;

    app.delete("/flags/checkout-redesign")
        .acting_as(&user)
        .await
        .assert_redirect_to("/flags");

    app.assert_database_count("targeting_rules", 1).await;

    Ok(())
}

#[laravel::test]
async fn deleting_an_environment_removes_its_rules(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let staging = create!(Environment::factory() { key: "staging" }).await?;
    let kept = Environment::factory().create().await?;

    let row = create!(FlagEnvironment::factory() { environment: &staging }).await?;
    let kept_row = create!(FlagEnvironment::factory() { environment: &kept }).await?;
    TargetingRule::factory()
        .count(2)
        .for_(TargetingRule::flag_environment, &row)
        .create()
        .await?;
    create!(TargetingRule::factory() { flag_environment: &kept_row }).await?;

    app.delete("/environments/staging")
        .acting_as(&user)
        .await
        .assert_redirect_to("/environments");

    app.assert_database_count("targeting_rules", 1).await;

    Ok(())
}

#[laravel::test]
async fn deleting_a_row_removes_its_rules(app: Application) -> laravel::Result<()> {
    let row = FlagEnvironment::factory().create().await?;
    let kept_row = FlagEnvironment::factory().create().await?;
    TargetingRule::factory()
        .count(2)
        .for_(TargetingRule::flag_environment, &row)
        .create()
        .await?;
    create!(TargetingRule::factory() { flag_environment: &kept_row }).await?;

    row.delete().await?;

    app.assert_database_count("targeting_rules", 1).await;

    Ok(())
}
