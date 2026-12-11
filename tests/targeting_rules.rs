use std::collections::HashSet;

use app::actions::revisions;
use app::evaluation::{FlagDefinition, Rollout, RuleDefinition, SavedGroups, evaluate};
use app::models::{
    Attribute, Condition, Environment, Flag, FlagEnvironment, Operator, SavedGroup, TargetingRule, User,
};
use app::seeders;
use laravel::db::Json;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use serde_json::{Map, json};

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
async fn a_rule_has_no_rollout_by_default(_app: Application) -> laravel::Result<()> {
    TargetingRule::factory().create().await?;

    let saved = TargetingRule::query().first_or_fail().await?;

    assert_eq!(saved.rollout_percentage, None);
    assert_eq!(saved.hash_attribute, "id");

    Ok(())
}

#[laravel::test]
async fn the_rollout_state_saves_its_percentage(_app: Application) -> laravel::Result<()> {
    TargetingRule::factory().rollout(25).create().await?;

    let saved = TargetingRule::query().first_or_fail().await?;

    assert_eq!(saved.rollout_percentage, Some(25));
    assert_eq!(saved.hash_attribute, "id");

    Ok(())
}

#[laravel::test]
async fn a_paused_rollout_keeps_its_zero(_app: Application) -> laravel::Result<()> {
    TargetingRule::factory().rollout(0).create().await?;

    let saved = TargetingRule::query().first_or_fail().await?;

    assert_eq!(saved.rollout_percentage, Some(0));

    Ok(())
}

#[laravel::test]
async fn a_rule_saves_its_own_hash_attribute(_app: Application) -> laravel::Result<()> {
    create!(TargetingRule::factory().rollout(10) { hash_attribute: "account_id" }).await?;

    let saved = TargetingRule::query().first_or_fail().await?;

    assert_eq!(saved.rollout_percentage, Some(10));
    assert_eq!(saved.hash_attribute, "account_id");

    Ok(())
}

#[laravel::test]
async fn a_rule_serializes_its_rollout(_app: Application) -> laravel::Result<()> {
    let plain = TargetingRule::factory().create().await?;
    let rollout = TargetingRule::factory().rollout(25).create().await?;

    let plain = serde_json::to_value(&plain)?;
    let rollout = serde_json::to_value(&rollout)?;

    assert_eq!(plain["rollout_percentage"], json!(null));
    assert_eq!(plain["hash_attribute"], json!("id"));
    assert_eq!(rollout["rollout_percentage"], json!(25));
    assert_eq!(rollout["hash_attribute"], json!("id"));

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

#[laravel::test]
async fn the_flag_page_sends_each_rows_rules_in_order(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let flag = create!(Flag::factory() { key: "checkout-redesign" }).await?;
    let development = create!(FlagEnvironment::factory() { flag: &flag }).await?;
    let staging = create!(FlagEnvironment::factory() { flag: &flag }).await?;

    let conditions = Json(vec![
        Condition::new("country", Operator::In, &["BR", "PT"]),
        Condition::new("plan", Operator::Equals, &["pro"]),
    ]);
    create!(TargetingRule::factory() { flag_environment: &development, position: 2, value: json!(false) }).await?;
    create!(TargetingRule::factory() { flag_environment: &development, position: 1, conditions }).await?;
    create!(TargetingRule::factory() { flag_environment: &staging, position: 1 }).await?;

    app.get("/flags/checkout-redesign")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Flags/Show")
        .has_count("live.flag_environments", 2)
        .equals("live.flag_environments.0.id", development.id)
        .has_count("live.flag_environments.0.targeting_rules", 2)
        .equals("live.flag_environments.0.targeting_rules.0.position", 1)
        .equals("live.flag_environments.0.targeting_rules.0.conditions.0.operator", "in")
        .equals("live.flag_environments.0.targeting_rules.0.conditions.0.values.1", "PT")
        .equals(
            "live.flag_environments.0.targeting_rules.0.conditions.1.attribute",
            "plan",
        )
        .equals("live.flag_environments.0.targeting_rules.0.value", true)
        .equals("live.flag_environments.0.targeting_rules.1.position", 2)
        .equals("live.flag_environments.0.targeting_rules.1.value", false)
        .has_count("live.flag_environments.1.targeting_rules", 1);

    Ok(())
}

#[laravel::test]
async fn an_off_row_still_sends_its_rules(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let flag = create!(Flag::factory() { key: "checkout-redesign" }).await?;
    let row = create!(FlagEnvironment::factory() { flag: &flag, enabled: false }).await?;
    create!(TargetingRule::factory() { flag_environment: &row }).await?;

    app.get("/flags/checkout-redesign")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("live.flag_environments.0.enabled", false)
        .has_count("live.flag_environments.0.targeting_rules", 1);

    Ok(())
}

#[laravel::test]
async fn the_seeder_adds_two_rules_in_development(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    let rules = TargetingRule::query()
        .with(TargetingRule::flag_environment.with((FlagEnvironment::flag, FlagEnvironment::environment)))
        .order_by(TargetingRule::position.asc())
        .get()
        .await?;

    assert_eq!(rules.len(), 2);
    for rule in &rules {
        assert_eq!(rule.flag_environment.flag.key, "checkout-redesign");
        assert_eq!(rule.flag_environment.environment.key, "development");
        assert_eq!(rule.value, json!(true));
    }
    assert_eq!(
        rules[0].conditions.0,
        vec![Condition::new("country", Operator::In, &["BR", "PT"])]
    );
    assert_eq!(rules[0].rollout_percentage, None);
    assert!(rules[1].conditions.0.is_empty());
    assert_eq!(rules[1].rollout_percentage, Some(50));
    assert_eq!(rules[1].hash_attribute, "id");

    Ok(())
}

#[laravel::test]
async fn the_flags_seeder_alone_adds_no_rules(app: Application) -> laravel::Result<()> {
    app.seed(seeders::flags).await;

    app.assert_database_count("targeting_rules", 0).await;

    Ok(())
}

const RULE_FORM: &str = "/flags/checkout-redesign/environments/development/rules/create";
const RULES: &str = "/flags/checkout-redesign/environments/development/rules";

async fn checkout_and_development() -> laravel::Result<(Flag, Environment)> {
    let flag = create!(Flag::factory() { key: "checkout-redesign" }).await?;
    let development = create!(Environment::factory() { key: "development" }).await?;

    Ok((flag, development))
}

fn condition(attribute: &str, operator: &str, values: &[&str]) -> serde_json::Value {
    json!({ "attribute": attribute, "operator": operator, "values": values })
}

#[laravel::test]
async fn the_rule_form_shows_the_flag_and_environment(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    checkout_and_development().await?;

    app.get(RULE_FORM)
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Flags/Rules/Create")
        .equals("flag.key", "checkout-redesign")
        .equals("environment.key", "development");

    Ok(())
}

#[laravel::test]
async fn a_guest_is_sent_from_the_rule_form_to_sign_in(app: Application) -> laravel::Result<()> {
    checkout_and_development().await?;

    app.get(RULE_FORM).await.assert_redirect_to("/login");

    // As Inertia's router sends it: a JSON body on an HTML visit.
    app.post(RULES)
        .json(json!({ "conditions": [], "value": "true" }))
        .header("x-inertia", "true")
        .header("accept", "text/html, application/xhtml+xml")
        .await
        .assert_redirect_to("/login")
        .assert_guest();

    app.assert_database_count("targeting_rules", 0).await;

    Ok(())
}

#[laravel::test]
async fn unknown_keys_on_the_rule_routes_are_not_found(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    checkout_and_development().await?;
    let body = json!({ "conditions": [], "value": "true" });

    app.get("/flags/nope/environments/development/rules/create")
        .acting_as(&user)
        .await
        .assert_not_found();
    app.get("/flags/checkout-redesign/environments/nope/rules/create")
        .acting_as(&user)
        .await
        .assert_not_found();
    app.post("/flags/nope/environments/development/rules")
        .acting_as(&user)
        .json(body.clone())
        .await
        .assert_not_found();
    app.post("/flags/checkout-redesign/environments/nope/rules")
        .acting_as(&user)
        .json(body)
        .await
        .assert_not_found();

    app.assert_database_count("targeting_rules", 0).await;

    Ok(())
}

#[laravel::test]
async fn saving_a_rule_adds_it_last(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let (flag, development) = checkout_and_development().await?;
    let row = create!(FlagEnvironment::factory() { flag: &flag, environment: &development }).await?;
    for position in [1, 3] {
        create!(TargetingRule::factory() { flag_environment: &row, position }).await?;
    }

    app.post(RULES)
        .acting_as(&user)
        .json(json!({
            "description": "Brazilian pro users",
            "conditions": [condition("country", "in", &["BR", "PT"]), condition("plan", "equals", &["pro"])],
            "value": "true",
        }))
        .await
        .assert_redirect_to("/flags/checkout-redesign");

    let row = drafted_row(&row).await?;
    let rules = row
        .targeting_rules()
        .order_by(TargetingRule::position.asc())
        .get()
        .await?;
    assert_eq!(rules.len(), 3);
    assert_eq!(rules[2].position, 4);
    assert_eq!(rules[2].description.as_deref(), Some("Brazilian pro users"));
    assert_eq!(
        rules[2].conditions.0,
        vec![
            Condition::new("country", Operator::In, &["BR", "PT"]),
            Condition::new("plan", Operator::Equals, &["pro"]),
        ]
    );
    assert_eq!(rules[2].value, json!(true));

    assert!(row.enabled, "an on row stays on");

    Ok(())
}

#[laravel::test]
async fn saving_where_the_flag_has_no_row_creates_it_off(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    checkout_and_development().await?;

    app.post(RULES)
        .acting_as(&user)
        .json(json!({ "conditions": [condition("country", "equals", &["BR"])], "value": "true" }))
        .await
        .assert_redirect_to("/flags/checkout-redesign");

    let row = FlagEnvironment::query().first_or_fail().await?;
    assert!(!row.enabled);

    let rule = TargetingRule::query().first_or_fail().await?;
    assert_eq!(rule.flag_environment_id, row.id);
    assert_eq!(rule.position, 1);
    assert_eq!(rule.description, None);

    Ok(())
}

#[laravel::test]
async fn a_rule_may_have_no_conditions(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    checkout_and_development().await?;

    app.post(RULES)
        .acting_as(&user)
        .json(json!({ "conditions": [], "value": "false" }))
        .await
        .assert_redirect_to("/flags/checkout-redesign");

    let rule = TargetingRule::query().first_or_fail().await?;
    assert!(rule.conditions.0.is_empty());
    assert_eq!(rule.value, json!(false));

    Ok(())
}

#[laravel::test]
async fn attributes_and_values_are_trimmed(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    checkout_and_development().await?;

    app.post(RULES)
        .acting_as(&user)
        .json(json!({ "conditions": [condition(" country ", "in", &[" BR ", "PT "])], "value": "true" }))
        .await
        .assert_redirect_to("/flags/checkout-redesign");

    let rule = TargetingRule::query().first_or_fail().await?;
    assert_eq!(
        rule.conditions.0,
        vec![Condition::new("country", Operator::In, &["BR", "PT"])]
    );

    Ok(())
}

#[laravel::test]
async fn every_invalid_field_reports_at_once(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    checkout_and_development().await?;

    app.post(RULES)
        .acting_as(&user)
        .json(json!({
            "description": "x".repeat(256),
            "conditions": [
                condition("country", "equals", &["BR"]),
                condition("", "equals", &["BR"]),
                condition("1st-visit", "equals", &["yes"]),
                condition("country", "in", &[]),
                condition("age", "greater_than", &["ten"]),
                condition("plan", "equals", &["pro", "team"]),
            ],
            "value": "maybe",
        }))
        .await
        .assert_invalid(&[
            "description",
            "conditions.1.attribute",
            "conditions.2.attribute",
            "conditions.3.values",
            "conditions.4.values",
            "conditions.5.values",
            "value",
        ])
        .assert_valid(&["conditions.0.attribute", "conditions.0.operator", "conditions.0.values"])
        .assert_invalid_messages(&[
            ("conditions.1.attribute", "The attribute field is required."),
            ("conditions.3.values", "Enter at least one value."),
            ("conditions.4.values", "Enter a number."),
            ("conditions.5.values", "Enter one value."),
            ("value", "The value must be true or false."),
        ]);

    app.assert_database_count("targeting_rules", 0).await;
    app.assert_database_count("flag_environments", 0).await;

    Ok(())
}

#[laravel::test]
async fn an_unknown_operator_is_rejected(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    checkout_and_development().await?;

    app.post(RULES)
        .acting_as(&user)
        .json(json!({ "conditions": [condition("plan", "between", &["a"])], "value": "true" }))
        .await
        .assert_invalid(&["conditions.0.operator"])
        .assert_invalid_messages(&[("conditions.0.operator", "The selected operator is invalid.")]);

    app.assert_database_count("targeting_rules", 0).await;

    Ok(())
}

#[laravel::test]
async fn a_rule_has_at_most_20_conditions(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    checkout_and_development().await?;
    let conditions = vec![condition("country", "equals", &["BR"]); 21];

    app.post(RULES)
        .acting_as(&user)
        .json(json!({ "conditions": conditions, "value": "true" }))
        .await
        .assert_invalid(&["conditions"]);

    Ok(())
}

#[laravel::test]
async fn a_group_operator_takes_one_group(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    checkout_and_development().await?;

    for operator in ["in_group", "not_in_group", "matches_group", "not_matches_group"] {
        let condition = json!({ "attribute": "id", "operator": operator, "values": ["beta-testers", "staff"] });
        app.post(RULES)
            .acting_as(&user)
            .json(json!({ "conditions": [condition], "value": "true" }))
            .await
            .assert_invalid_messages(&[("conditions.0.values", "Enter one value.")]);
    }

    Ok(())
}

#[laravel::test]
async fn in_takes_at_most_100_values(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    checkout_and_development().await?;
    let values: Vec<String> = (1..=101).map(|n| n.to_string()).collect();

    app.post(RULES)
        .acting_as(&user)
        .json(json!({ "conditions": [{ "attribute": "id", "operator": "in", "values": values }], "value": "true" }))
        .await
        .assert_invalid_messages(&[("conditions.0.values", "Enter at most 100 values.")]);

    Ok(())
}

#[laravel::test]
async fn numeric_operators_take_numbers(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    checkout_and_development().await?;

    app.post(RULES)
        .acting_as(&user)
        .json(json!({
            "conditions": [
                condition("score", "greater_than", &["2.5"]),
                condition("balance", "less_than", &["-1"]),
                condition("views", "greater_than_or_equal", &["1e3"]),
            ],
            "value": "true",
        }))
        .await
        .assert_redirect_to("/flags/checkout-redesign");

    app.assert_database_count("targeting_rules", 1).await;

    Ok(())
}

#[laravel::test]
async fn the_served_value_must_fit_the_flags_type(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    create!(Environment::factory() { key: "development" }).await?;
    Flag::factory().number().create().key("max-upload-mb").await?;
    Flag::factory().json().create().key("pricing-config").await?;
    Flag::factory().string().create().key("welcome-message").await?;

    for (key, value, message) in [
        ("max-upload-mb", "abc", "The value must be a number."),
        ("pricing-config", "{", "The value must be valid JSON."),
    ] {
        app.post(format!("/flags/{key}/environments/development/rules"))
            .acting_as(&user)
            .json(json!({ "conditions": [], "value": value }))
            .await
            .assert_invalid_messages(&[("value", message)]);
    }

    app.post("/flags/welcome-message/environments/development/rules")
        .acting_as(&user)
        .json(json!({ "conditions": [], "value": "Olá!" }))
        .await
        .assert_redirect_to("/flags/welcome-message");

    let rule = TargetingRule::query().first_or_fail().await?;
    assert_eq!(rule.value, json!("Olá!"));
    app.assert_database_count("targeting_rules", 1).await;

    Ok(())
}

#[laravel::test]
async fn adding_a_rule_saves_its_rollout(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    checkout_and_development().await?;

    app.post(RULES)
        .acting_as(&user)
        .json(json!({
            "conditions": [],
            "value": "true",
            "rollout_percentage": "25",
            "hash_attribute": "company_id",
        }))
        .await
        .assert_redirect_to("/flags/checkout-redesign");

    let rule = TargetingRule::query().first_or_fail().await?;
    assert_eq!(rule.rollout_percentage, Some(25));
    assert_eq!(rule.hash_attribute, "company_id");

    Ok(())
}

#[laravel::test]
async fn a_rule_may_roll_out_to_0_or_100_percent(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    checkout_and_development().await?;

    for percentage in ["0", "100"] {
        app.post(RULES)
            .acting_as(&user)
            .json(
                json!({ "conditions": [], "value": "true", "rollout_percentage": percentage, "hash_attribute": "id" }),
            )
            .await
            .assert_redirect_to("/flags/checkout-redesign");
    }

    let rules = TargetingRule::query()
        .order_by(TargetingRule::position.asc())
        .get()
        .await?;
    let percentages: Vec<_> = rules.iter().map(|rule| rule.rollout_percentage).collect();
    assert_eq!(percentages, [Some(0), Some(100)]);

    Ok(())
}

#[laravel::test]
async fn a_rule_without_a_percentage_has_no_rollout(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    checkout_and_development().await?;

    app.post(RULES)
        .acting_as(&user)
        .json(json!({ "conditions": [], "value": "true" }))
        .await
        .assert_redirect_to("/flags/checkout-redesign");
    app.post(RULES)
        .acting_as(&user)
        .json(json!({ "conditions": [], "value": "true", "rollout_percentage": null, "hash_attribute": "company_id" }))
        .await
        .assert_redirect_to("/flags/checkout-redesign");

    app.assert_database_count("targeting_rules", 2).await;
    for rule in TargetingRule::query().get().await? {
        assert_eq!(rule.rollout_percentage, None);
        assert_eq!(
            rule.hash_attribute, "id",
            "an attribute without a percentage isn't kept"
        );
    }

    Ok(())
}

#[laravel::test]
async fn the_percentage_must_be_a_whole_number_from_0_to_100(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    checkout_and_development().await?;

    for percentage in ["101", "-1", "2.5", "05", "abc"] {
        app.post(RULES)
            .acting_as(&user)
            .json(json!({
                "conditions": [],
                "value": "maybe",
                "rollout_percentage": percentage,
                "hash_attribute": "id",
            }))
            .await
            .assert_invalid(&["rollout_percentage", "value"])
            .assert_valid(&["hash_attribute"])
            .assert_invalid_messages(&[("rollout_percentage", "Enter a whole number from 0 to 100.")]);
    }

    app.assert_database_count("targeting_rules", 0).await;

    Ok(())
}

#[laravel::test]
async fn a_percentage_needs_a_hash_attribute(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    checkout_and_development().await?;
    let too_long = "a".repeat(65);

    let cases = [
        ("", Some("Enter the attribute to bucket users by.")),
        (
            "1st-visit",
            Some(
                "The attribute may only use letters, digits, dashes, underscores and dots, and must start with a letter or underscore.",
            ),
        ),
        (too_long.as_str(), None),
    ];

    for (hash_attribute, message) in cases {
        let response = app
            .post(RULES)
            .acting_as(&user)
            .json(json!({
                "conditions": [],
                "value": "true",
                "rollout_percentage": "25",
                "hash_attribute": hash_attribute,
            }))
            .await;
        response.assert_invalid(&["hash_attribute"]);
        if let Some(message) = message {
            response.assert_invalid_messages(&[("hash_attribute", message)]);
        }
    }

    app.assert_database_count("targeting_rules", 0).await;

    Ok(())
}

/// The rule as the flag page shows it after a write: its copy in the flag's draft, or the rule
/// itself while no draft is open.
async fn drafted(rule: &TargetingRule) -> laravel::Result<TargetingRule> {
    let row = FlagEnvironment::find_or_fail(rule.flag_environment_id).await?;
    let flag = Flag::find_or_fail(row.flag_id).await?;
    let environment = Environment::find_or_fail(row.environment_id).await?;

    revisions::copy_in(&revisions::current(&flag).await?, &environment, rule).await
}

/// The row for the same flag and environment, as the flag page shows it after a write.
async fn drafted_row(row: &FlagEnvironment) -> laravel::Result<FlagEnvironment> {
    let flag = Flag::find_or_fail(row.flag_id).await?;
    let current = revisions::current(&flag).await?;

    FlagEnvironment::query()
        .filter(
            FlagEnvironment::flag_revision_id.eq(current.id) & FlagEnvironment::environment_id.eq(row.environment_id),
        )
        .first_or_fail()
        .await
}

fn rule_url(rule: &TargetingRule) -> String {
    format!("{RULES}/{}", rule.id)
}

/// Rules at positions 1, 2 and 3 for `checkout-redesign` in `development`.
async fn three_rules() -> laravel::Result<(FlagEnvironment, Vec<TargetingRule>)> {
    let (flag, development) = checkout_and_development().await?;
    let row = create!(FlagEnvironment::factory() { flag: &flag, environment: &development }).await?;
    let mut rules = Vec::new();
    for position in [1, 2, 3] {
        rules.push(create!(TargetingRule::factory() { flag_environment: &row, position }).await?);
    }

    Ok((row, rules))
}

#[laravel::test]
async fn the_edit_form_shows_the_rule(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let (_, rules) = three_rules().await?;

    app.get(format!("{}/edit", rule_url(&rules[1])))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Flags/Rules/Edit")
        .equals("flag.key", "checkout-redesign")
        .equals("environment.key", "development")
        .equals("rule.id", rules[1].id)
        .equals("rule.conditions.0.attribute", "country")
        .equals("rule.value", true);

    Ok(())
}

#[laravel::test]
async fn a_guest_cannot_edit_or_delete_a_rule(app: Application) -> laravel::Result<()> {
    let (_, rules) = three_rules().await?;
    let url = rule_url(&rules[0]);

    app.get(format!("{url}/edit")).await.assert_redirect_to("/login");
    app.put(url.as_str())
        .json(json!({ "conditions": [], "value": "false" }))
        .header("x-inertia", "true")
        .header("accept", "text/html, application/xhtml+xml")
        .await
        .assert_redirect_to("/login");
    app.delete(url.as_str())
        .header("x-inertia", "true")
        .header("accept", "text/html, application/xhtml+xml")
        .await
        .assert_redirect_to("/login");

    let rule = rules[0].fresh().await?.expect("the rule stays");
    assert_eq!(rule.value, json!(true));
    assert_eq!(rule.conditions.0.len(), 1);

    Ok(())
}

#[laravel::test]
async fn another_flags_or_environments_rule_is_not_found(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let (flag, development) = checkout_and_development().await?;
    let staging = create!(Environment::factory() { key: "staging" }).await?;
    let other_flag = create!(Flag::factory() { key: "other-flag" }).await?;

    let in_staging = create!(FlagEnvironment::factory() { flag: &flag, environment: &staging }).await?;
    let of_other_flag = create!(FlagEnvironment::factory() { flag: &other_flag, environment: &development }).await?;
    let staging_rule = create!(TargetingRule::factory() { flag_environment: &in_staging }).await?;
    let other_flags_rule = create!(TargetingRule::factory() { flag_environment: &of_other_flag }).await?;

    let body = json!({ "conditions": [], "value": "false" });
    let urls = [
        rule_url(&staging_rule),
        rule_url(&other_flags_rule),
        format!("{RULES}/{}", other_flags_rule.id + 1000),
    ];

    for url in urls {
        app.get(format!("{url}/edit")).acting_as(&user).await.assert_not_found();
        app.put(url.as_str())
            .acting_as(&user)
            .json(body.clone())
            .await
            .assert_not_found();
        app.delete(url.as_str()).acting_as(&user).await.assert_not_found();
    }

    app.assert_database_count("targeting_rules", 2).await;
    for rule in [staging_rule, other_flags_rule] {
        assert_eq!(rule.fresh().await?.expect("the rule stays").value, json!(true));
    }

    Ok(())
}

#[laravel::test]
async fn saving_changes_keeps_the_position(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let (_, rules) = three_rules().await?;

    app.put(rule_url(&rules[1]))
        .acting_as(&user)
        .json(json!({
            "description": "Big teams",
            "conditions": [condition("seats", "greater_than_or_equal", &["50"])],
            "value": "false",
        }))
        .await
        .assert_redirect_to("/flags/checkout-redesign");

    let rule = drafted(&rules[1]).await?;
    assert_eq!(rule.position, 2);
    assert_eq!(rule.description.as_deref(), Some("Big teams"));
    assert_eq!(
        rule.conditions.0,
        vec![Condition::new("seats", Operator::GreaterThanOrEqual, &["50"])]
    );
    assert_eq!(rule.value, json!(false));

    for other in [&rules[0], &rules[2]] {
        assert_eq!(drafted(other).await?.value, json!(true));
    }

    Ok(())
}

#[laravel::test]
async fn saving_a_blank_description_clears_it(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let (flag, development) = checkout_and_development().await?;
    let row = create!(FlagEnvironment::factory() { flag: &flag, environment: &development }).await?;
    let rule = create!(TargetingRule::factory() { flag_environment: &row, description: "Brazil" }).await?;

    app.put(rule_url(&rule))
        .acting_as(&user)
        .json(json!({ "description": "", "conditions": [], "value": "true" }))
        .await
        .assert_redirect_to("/flags/checkout-redesign");

    let rule = drafted(&rule).await?;
    assert_eq!(rule.description, None);
    assert!(rule.conditions.0.is_empty());

    Ok(())
}

#[laravel::test]
async fn editing_validates_like_adding(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let (_, rules) = three_rules().await?;

    app.put(rule_url(&rules[0]))
        .acting_as(&user)
        .json(json!({
            "conditions": [
                condition("", "equals", &["BR"]),
                condition("country", "in", &[]),
                condition("age", "less_than", &["old"]),
            ],
            "value": "yes",
        }))
        .await
        .assert_invalid(&[
            "conditions.0.attribute",
            "conditions.1.values",
            "conditions.2.values",
            "value",
        ])
        .assert_invalid_messages(&[
            ("conditions.0.attribute", "The attribute field is required."),
            ("conditions.1.values", "Enter at least one value."),
            ("conditions.2.values", "Enter a number."),
            ("value", "The value must be true or false."),
        ]);

    let rule = rules[0].fresh().await?.expect("the rule stays");
    assert_eq!(
        rule.conditions.0,
        vec![Condition::new("country", Operator::Equals, &["BR"])]
    );
    assert_eq!(rule.value, json!(true));

    Ok(())
}

#[laravel::test]
async fn the_edit_form_shows_the_rollout(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let (flag, development) = checkout_and_development().await?;
    let row = create!(FlagEnvironment::factory() { flag: &flag, environment: &development }).await?;
    let rule =
        create!(TargetingRule::factory().rollout(25) { flag_environment: &row, hash_attribute: "company_id" }).await?;

    app.get(format!("{}/edit", rule_url(&rule)))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("rule.rollout_percentage", 25)
        .equals("rule.hash_attribute", "company_id");

    Ok(())
}

#[laravel::test]
async fn editing_a_rule_saves_its_rollout(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let (_, rules) = three_rules().await?;

    app.put(rule_url(&rules[0]))
        .acting_as(&user)
        .json(json!({
            "conditions": [condition("country", "equals", &["BR"])],
            "value": "true",
            "rollout_percentage": "50",
            "hash_attribute": "account_id",
        }))
        .await
        .assert_redirect_to("/flags/checkout-redesign");

    let rule = drafted(&rules[0]).await?;
    assert_eq!(rule.rollout_percentage, Some(50));
    assert_eq!(rule.hash_attribute, "account_id");

    Ok(())
}

#[laravel::test]
async fn turning_the_rollout_off_clears_it(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let (flag, development) = checkout_and_development().await?;
    let row = create!(FlagEnvironment::factory() { flag: &flag, environment: &development }).await?;
    let rule =
        create!(TargetingRule::factory().rollout(25) { flag_environment: &row, hash_attribute: "company_id" }).await?;

    app.put(rule_url(&rule))
        .acting_as(&user)
        .json(json!({ "conditions": [], "value": "true", "rollout_percentage": null, "hash_attribute": null }))
        .await
        .assert_redirect_to("/flags/checkout-redesign");

    let rule = drafted(&rule).await?;
    assert_eq!(rule.rollout_percentage, None);
    assert_eq!(rule.hash_attribute, "id");

    Ok(())
}

#[laravel::test]
async fn deleting_removes_only_that_rule(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let (row, rules) = three_rules().await?;
    let elsewhere = TargetingRule::factory().create().await?;

    app.delete(rule_url(&rules[1]))
        .acting_as(&user)
        .await
        .assert_redirect_to("/flags/checkout-redesign");

    let positions: Vec<_> = drafted_row(&row)
        .await?
        .targeting_rules()
        .order_by(TargetingRule::position.asc())
        .get()
        .await?
        .into_iter()
        .map(|rule| rule.position)
        .collect();
    assert_eq!(positions, [1, 3]);
    assert!(elsewhere.fresh().await?.is_some(), "another row's rule stays");

    Ok(())
}

fn position_url(rule: &TargetingRule) -> String {
    format!("{}/position", rule_url(rule))
}

/// Each rule's position as the flag page shows it: in the draft once one is open.
async fn positions(rules: &[TargetingRule]) -> laravel::Result<Vec<i32>> {
    let mut positions = Vec::new();
    for rule in rules {
        positions.push(drafted(rule).await?.position);
    }

    Ok(positions)
}

#[laravel::test]
async fn moving_up_swaps_with_the_rule_above(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let (_, rules) = three_rules().await?;

    app.put(position_url(&rules[2]))
        .acting_as(&user)
        .json(json!({ "direction": "up" }))
        .await
        .assert_redirect_to("/flags/checkout-redesign");

    assert_eq!(positions(&rules).await?, [1, 3, 2]);

    app.get("/flags/checkout-redesign")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("draft.flag_environments.0.targeting_rules.0.origin_id", rules[0].id)
        .equals("draft.flag_environments.0.targeting_rules.1.origin_id", rules[2].id)
        .equals("draft.flag_environments.0.targeting_rules.2.origin_id", rules[1].id);

    Ok(())
}

#[laravel::test]
async fn moving_down_swaps_with_the_rule_below(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let (_, rules) = three_rules().await?;

    app.put(position_url(&rules[0]))
        .acting_as(&user)
        .json(json!({ "direction": "down" }))
        .await
        .assert_redirect_to("/flags/checkout-redesign");

    assert_eq!(positions(&rules).await?, [2, 1, 3]);

    Ok(())
}

#[laravel::test]
async fn moving_past_either_end_changes_nothing(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let (_, rules) = three_rules().await?;

    for (rule, direction) in [(&rules[0], "up"), (&rules[2], "down")] {
        app.put(position_url(rule))
            .acting_as(&user)
            .json(json!({ "direction": direction }))
            .await
            .assert_redirect_to("/flags/checkout-redesign");
    }

    assert_eq!(positions(&rules).await?, [1, 2, 3]);

    Ok(())
}

#[laravel::test]
async fn moving_skips_a_gap(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let (flag, development) = checkout_and_development().await?;
    let row = create!(FlagEnvironment::factory() { flag: &flag, environment: &development }).await?;
    let first = create!(TargetingRule::factory() { flag_environment: &row, position: 1 }).await?;
    let second = create!(TargetingRule::factory() { flag_environment: &row, position: 4 }).await?;

    app.put(position_url(&second))
        .acting_as(&user)
        .json(json!({ "direction": "up" }))
        .await
        .assert_redirect_to("/flags/checkout-redesign");

    assert_eq!(positions(&[first, second]).await?, [4, 1]);

    Ok(())
}

#[laravel::test]
async fn other_environments_rules_do_not_move(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let (row, rules) = three_rules().await?;
    let staging = create!(Environment::factory() { key: "staging" }).await?;
    let in_staging = create!(FlagEnvironment::factory() { flag_id: row.flag_id, environment: &staging }).await?;
    let staging_rule = create!(TargetingRule::factory() { flag_environment: &in_staging, position: 2 }).await?;

    app.put(position_url(&rules[2]))
        .acting_as(&user)
        .json(json!({ "direction": "up" }))
        .await
        .assert_redirect_to("/flags/checkout-redesign");

    assert_eq!(positions(&rules).await?, [1, 3, 2]);
    assert_eq!(positions(&[staging_rule]).await?, [2]);

    Ok(())
}

#[laravel::test]
async fn moving_another_flags_or_environments_rule_is_not_found(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let (row, rules) = three_rules().await?;
    let staging = create!(Environment::factory() { key: "staging" }).await?;
    let other_flag = create!(Flag::factory() { key: "other-flag" }).await?;
    let development = Environment::query()
        .filter(Environment::key.eq("development"))
        .first_or_fail()
        .await?;

    let in_staging = create!(FlagEnvironment::factory() { flag_id: row.flag_id, environment: &staging }).await?;
    let of_other_flag = create!(FlagEnvironment::factory() { flag: &other_flag, environment: &development }).await?;
    let staging_rule = create!(TargetingRule::factory() { flag_environment: &in_staging, position: 2 }).await?;
    let other_flags_rule = create!(TargetingRule::factory() { flag_environment: &of_other_flag, position: 2 }).await?;

    let urls = [
        position_url(&staging_rule),
        position_url(&other_flags_rule),
        format!("{RULES}/{}/position", other_flags_rule.id + 1000),
    ];
    for url in urls {
        app.put(url.as_str())
            .acting_as(&user)
            .json(json!({ "direction": "up" }))
            .await
            .assert_not_found();
    }

    assert_eq!(positions(&rules).await?, [1, 2, 3]);
    assert_eq!(positions(&[staging_rule, other_flags_rule]).await?, [2, 2]);

    Ok(())
}

#[laravel::test]
async fn the_direction_must_be_up_or_down(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let (_, rules) = three_rules().await?;

    for body in [json!({ "direction": "sideways" }), json!({})] {
        app.put(position_url(&rules[1]))
            .acting_as(&user)
            .json(body)
            .await
            .assert_invalid(&["direction"]);
    }

    assert_eq!(positions(&rules).await?, [1, 2, 3]);

    Ok(())
}

#[laravel::test]
async fn a_guest_cannot_move_a_rule(app: Application) -> laravel::Result<()> {
    let (_, rules) = three_rules().await?;

    app.put(position_url(&rules[1]))
        .json(json!({ "direction": "up" }))
        .header("x-inertia", "true")
        .header("accept", "text/html, application/xhtml+xml")
        .await
        .assert_redirect_to("/login");

    assert_eq!(positions(&rules).await?, [1, 2, 3]);

    Ok(())
}

fn rollout_url(rule: &TargetingRule) -> String {
    format!("{}/rollout", rule_url(rule))
}

/// A 25% rule by `company_id` for `checkout-redesign` in `development`, second in place,
/// matching `country equals BR`, with a description.
async fn quarter_rollout() -> laravel::Result<TargetingRule> {
    let (flag, development) = checkout_and_development().await?;
    let row = create!(FlagEnvironment::factory() { flag: &flag, environment: &development }).await?;

    create!(TargetingRule::factory().rollout(25) {
        flag_environment: &row,
        position: 2,
        description: "A quarter of Brazil",
        hash_attribute: "company_id",
    })
    .await
}

/// The ids from `u_1` to `u_1000`, all in Brazil, that the rule serves, built from its
/// columns as `definition` builds it.
fn served(rule: &TargetingRule) -> HashSet<String> {
    let flag = FlagDefinition {
        key: "checkout-redesign".into(),
        enabled: true,
        default_value: json!(false),
        rules: vec![RuleDefinition {
            id: rule.id,
            conditions: rule.conditions.0.clone(),
            rollout: rule.rollout_percentage.map(|percentage| Rollout {
                percentage: u32::try_from(percentage).expect("a saved percentage"),
                hash_attribute: rule.hash_attribute.clone(),
            }),
            value: rule.value.clone(),
        }],
    };

    (1..=1_000)
        .map(|number| format!("u_{number}"))
        .filter(|id| {
            let attributes = Map::from_iter([
                ("country".to_string(), json!("BR")),
                (rule.hash_attribute.clone(), json!(id)),
            ]);

            evaluate(&flag, &attributes, &SavedGroups::new()).value == Some(rule.value.clone())
        })
        .collect()
}

#[laravel::test]
async fn saving_a_percentage_changes_only_the_percentage(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let rule = quarter_rollout().await?;

    app.put(rollout_url(&rule))
        .acting_as(&user)
        .json(json!({ "rollout_percentage": "50" }))
        .await
        .assert_redirect_to("/flags/checkout-redesign");

    let saved = drafted(&rule).await?;
    assert_eq!(saved.rollout_percentage, Some(50));
    assert_eq!(saved.hash_attribute, "company_id");
    assert_eq!(saved.conditions.0, rule.conditions.0);
    assert_eq!(saved.value, rule.value);
    assert_eq!(saved.description.as_deref(), Some("A quarter of Brazil"));
    assert_eq!(saved.position, 2);

    Ok(())
}

#[laravel::test]
async fn widening_a_saved_rollout_keeps_everyone_in(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let rule = quarter_rollout().await?;
    let quarter = served(&rule);

    app.put(rollout_url(&rule))
        .acting_as(&user)
        .json(json!({ "rollout_percentage": "50" }))
        .await
        .assert_redirect_to("/flags/checkout-redesign");
    let half = served(&drafted(&rule).await?);

    let dropped: Vec<_> = quarter.difference(&half).collect();
    assert!(
        dropped.is_empty(),
        "{} users left when the rollout widened: {dropped:?}",
        dropped.len()
    );
    assert!(half.len() > quarter.len());

    Ok(())
}

#[laravel::test]
async fn a_new_percentage_must_be_a_whole_number_from_0_to_100(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let rule = quarter_rollout().await?;

    for percentage in ["101", "-1", "2.5", ""] {
        app.put(rollout_url(&rule))
            .acting_as(&user)
            .json(json!({ "rollout_percentage": percentage }))
            .await
            .assert_invalid_messages(&[("rollout_percentage", "Enter a whole number from 0 to 100.")]);
    }

    assert_eq!(
        rule.fresh().await?.expect("the rule stays").rollout_percentage,
        Some(25)
    );

    Ok(())
}

#[laravel::test]
async fn another_flags_or_environments_rollout_is_not_found(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let (flag, development) = checkout_and_development().await?;
    let staging = create!(Environment::factory() { key: "staging" }).await?;
    let other_flag = create!(Flag::factory() { key: "other-flag" }).await?;

    let in_staging = create!(FlagEnvironment::factory() { flag: &flag, environment: &staging }).await?;
    let of_other_flag = create!(FlagEnvironment::factory() { flag: &other_flag, environment: &development }).await?;
    let staging_rule = create!(TargetingRule::factory().rollout(25) { flag_environment: &in_staging }).await?;
    let other_flags_rule = create!(TargetingRule::factory().rollout(25) { flag_environment: &of_other_flag }).await?;

    let urls = [
        rollout_url(&staging_rule),
        rollout_url(&other_flags_rule),
        format!("{RULES}/{}/rollout", other_flags_rule.id + 1000),
    ];
    for url in urls {
        app.put(url.as_str())
            .acting_as(&user)
            .json(json!({ "rollout_percentage": "50" }))
            .await
            .assert_not_found();
    }

    for rule in [staging_rule, other_flags_rule] {
        assert_eq!(
            rule.fresh().await?.expect("the rule stays").rollout_percentage,
            Some(25)
        );
    }

    Ok(())
}

#[laravel::test]
async fn a_rule_without_a_rollout_has_no_percentage_to_change(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let (_, rules) = three_rules().await?;

    app.put(rollout_url(&rules[0]))
        .acting_as(&user)
        .json(json!({ "rollout_percentage": "50" }))
        .await
        .assert_not_found();

    assert_eq!(
        rules[0].fresh().await?.expect("the rule stays").rollout_percentage,
        None
    );

    Ok(())
}

#[laravel::test]
async fn a_guest_cannot_change_a_percentage(app: Application) -> laravel::Result<()> {
    let rule = quarter_rollout().await?;

    app.put(rollout_url(&rule))
        .json(json!({ "rollout_percentage": "50" }))
        .header("x-inertia", "true")
        .header("accept", "text/html, application/xhtml+xml")
        .await
        .assert_redirect_to("/login");

    assert_eq!(
        rule.fresh().await?.expect("the rule stays").rollout_percentage,
        Some(25)
    );

    Ok(())
}

/// The seeded pair: `beta-testers`, five IDs on `id`, and `internal-staff`, one condition.
async fn two_groups() -> laravel::Result<(SavedGroup, SavedGroup)> {
    let ids = Json(["u_1", "u_2", "u_3", "u_4", "u_5"].map(String::from).to_vec());
    let testers = create!(SavedGroup::factory() { key: "beta-testers", name: "Beta testers", ids }).await?;
    let staff = create!(SavedGroup::factory().conditions() { key: "internal-staff", name: "Internal staff" }).await?;

    Ok((testers, staff))
}

async fn last_rule() -> laravel::Result<TargetingRule> {
    TargetingRule::query()
        .order_by(TargetingRule::id.desc())
        .first_or_fail()
        .await
}

#[laravel::test]
async fn a_rule_saves_with_each_group_operator(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    checkout_and_development().await?;
    two_groups().await?;

    let saved = [
        (
            condition("account_id", "in_group", &["beta-testers"]),
            Condition::new("account_id", Operator::InGroup, &["beta-testers"]),
        ),
        (
            condition("id", "not_in_group", &["beta-testers"]),
            Condition::new("id", Operator::NotInGroup, &["beta-testers"]),
        ),
        // The attribute isn't read, so whatever the form sent is dropped.
        (
            condition("email", "matches_group", &["internal-staff"]),
            Condition::new("", Operator::MatchesGroup, &["internal-staff"]),
        ),
        (
            json!({ "operator": "not_matches_group", "values": ["internal-staff"] }),
            Condition::new("", Operator::NotMatchesGroup, &["internal-staff"]),
        ),
    ];
    for (sent, condition) in saved {
        app.post(RULES)
            .acting_as(&user)
            .json(json!({ "conditions": [sent], "value": "true" }))
            .await
            .assert_redirect_to("/flags/checkout-redesign");

        assert_eq!(last_rule().await?.conditions.0, vec![condition]);
    }

    Ok(())
}

#[laravel::test]
async fn a_group_rule_names_a_group_of_its_kind(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    checkout_and_development().await?;
    two_groups().await?;

    app.post(RULES)
        .acting_as(&user)
        .json(json!({
            "conditions": [
                condition("id", "in_group", &["old-testers"]),
                condition("id", "in_group", &["internal-staff"]),
                condition("id", "not_matches_group", &["beta-testers"]),
                condition("id", "not_in_group", &[]),
                condition("", "in_group", &["beta-testers"]),
            ],
            "value": "true",
        }))
        .await
        .assert_invalid_messages(&[
            ("conditions.0.values", "No saved group has the key old-testers."),
            ("conditions.1.values", "Choose an ID group."),
            ("conditions.2.values", "Choose a condition group."),
            ("conditions.3.values", "Choose a group."),
            ("conditions.4.attribute", "The attribute field is required."),
        ]);
    app.assert_database_count("targeting_rules", 0).await;

    Ok(())
}

#[laravel::test]
async fn the_rule_forms_list_every_group_by_name(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let (_, rules) = three_rules().await?;
    create!(SavedGroup::factory() { key: "accountants", name: "Accountants" }).await?;
    two_groups().await?;

    for url in [RULE_FORM.to_string(), format!("{}/edit", rule_url(&rules[0]))] {
        app.get(url.as_str())
            .acting_as(&user)
            .await
            .assert_inertia()
            .has_count("saved_groups", 3)
            .equals("saved_groups.0.name", "Accountants")
            .equals("saved_groups.1.key", "beta-testers")
            .equals("saved_groups.1.attribute", "id")
            .equals("saved_groups.1.id_count", 5)
            .equals("saved_groups.2.kind", "conditions")
            .missing("saved_groups.1.ids");
    }

    Ok(())
}

#[laravel::test]
async fn the_flag_page_sends_the_groups_its_rules_name(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let (row, rules) = three_rules().await?;
    two_groups().await?;
    create!(SavedGroup::factory() { key: "unused" }).await?;
    let mut live = rules[0].clone();
    update!(live {
        conditions: Json(vec![Condition::new("id", Operator::InGroup, &["beta-testers"])])
    })
    .await?;

    app.post(RULES)
        .acting_as(&user)
        .json(json!({ "conditions": [condition("", "matches_group", &["internal-staff"])], "value": "true" }))
        .await
        .assert_redirect_to("/flags/checkout-redesign");
    assert_ne!(drafted_row(&row).await?.id, row.id, "the rule went to a draft");

    app.get("/flags/checkout-redesign")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("saved_groups", 2)
        .equals("saved_groups.0.key", "beta-testers")
        .equals("saved_groups.0.name", "Beta testers")
        .equals("saved_groups.0.id_count", 5)
        .equals("saved_groups.1.key", "internal-staff");

    Ok(())
}

#[laravel::test]
async fn test_attributes_on_the_draft_agrees_with_a_new_group_rule(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let (flag, development) = checkout_and_development().await?;
    create!(FlagEnvironment::factory() { flag: &flag, environment: &development }).await?;
    two_groups().await?;

    app.post(RULES)
        .acting_as(&user)
        .json(json!({ "conditions": [condition("id", "in_group", &["beta-testers"])], "value": "true" }))
        .await
        .assert_redirect_to("/flags/checkout-redesign");
    let rule = last_rule().await?;
    let draft = revisions::open_draft(&flag).await?.expect("the rule opened a draft");

    let served = |id: &str| {
        app.post("/flags/checkout-redesign/evaluations")
            .acting_as(&user)
            .json(json!({ "attributes": json!({ "id": id }).to_string(), "revision": draft.number }))
            .follow_redirects()
    };

    served("u_3").await.assert_inertia().flash(
        "evaluations",
        json!([{ "environment_id": development.id, "value": true, "reason": "rule", "rule_id": rule.origin_id }]),
    );
    served("u_9").await.assert_inertia().flash(
        "evaluations",
        json!([{ "environment_id": development.id, "value": false, "reason": "default" }]),
    );

    Ok(())
}

/// Declares `id` (an identifier), `country`, `age`, `verified`, `plan` and an archived
/// `plan_tier`.
async fn schema() -> laravel::Result<()> {
    create!(Attribute::factory().string().identifier() { key: "id" }).await?;
    create!(Attribute::factory().string() { key: "country" }).await?;
    create!(Attribute::factory().number() { key: "age" }).await?;
    create!(Attribute::factory().boolean() { key: "verified" }).await?;
    create!(Attribute::factory().enumeration(&["free", "pro", "enterprise"]) { key: "plan" }).await?;
    create!(Attribute::factory().enumeration(&["gold"]).archived() { key: "plan_tier" }).await?;

    Ok(())
}

#[laravel::test]
async fn without_a_schema_any_attribute_saves(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    checkout_and_development().await?;
    create!(Attribute::factory().archived() { key: "plan_tier" }).await?;

    app.post(RULES)
        .acting_as(&user)
        .json(json!({
            "conditions": [
                condition("plan_tier", "contains", &["gold"]),
                condition("account.plan", "greater_than", &["2"]),
            ],
            "value": "true",
            "rollout_percentage": "25",
            "hash_attribute": "account.id",
        }))
        .await
        .assert_redirect_to("/flags/checkout-redesign");

    let rule = TargetingRule::query().first_or_fail().await?;
    assert_eq!(
        *rule.conditions,
        [
            Condition::new("plan_tier", Operator::Contains, &["gold"]),
            Condition::new("account.plan", Operator::GreaterThan, &["2"]),
        ]
    );
    assert_eq!(rule.hash_attribute, "account.id");

    Ok(())
}

#[laravel::test]
async fn a_schema_limits_the_attributes(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    checkout_and_development().await?;
    schema().await?;

    for attribute in ["browser", "plan_tier"] {
        app.post(RULES)
            .acting_as(&user)
            .json(json!({
                "conditions": [condition("country", "equals", &["BR"]), condition(attribute, "equals", &["x"])],
                "value": "true",
            }))
            .await
            .assert_valid(&["conditions.0.attribute"])
            .assert_invalid_messages(&[(
                "conditions.1.attribute",
                format!("{attribute} isn't in the attribute schema.").as_str(),
            )]);
    }
    app.assert_database_count("targeting_rules", 0).await;

    create!(SavedGroup::factory().conditions() { key: "internal-staff" }).await?;
    app.post(RULES)
        .acting_as(&user)
        .json(json!({
            "conditions": [
                condition("", "matches_group", &["internal-staff"]),
                condition("country", "in", &["BR", "PT"]),
            ],
            "value": "true",
        }))
        .await
        .assert_redirect_to("/flags/checkout-redesign");
    app.assert_database_count("targeting_rules", 1).await;

    Ok(())
}

#[laravel::test]
async fn operators_must_fit_the_type(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    checkout_and_development().await?;
    schema().await?;
    create!(SavedGroup::factory() { key: "beta-testers" }).await?;

    for (attribute, operator, value, message) in [
        ("age", "contains", "1", "Choose an operator that fits a number."),
        (
            "verified",
            "greater_than",
            "1",
            "Choose an operator that fits a boolean.",
        ),
        ("plan", "contains", "pro", "Choose an operator that fits an enum."),
        (
            "country",
            "in_group",
            "beta-testers",
            "Only an identifier attribute can be in an ID group.",
        ),
    ] {
        app.post(RULES)
            .acting_as(&user)
            .json(json!({ "conditions": [condition(attribute, operator, &[value])], "value": "true" }))
            .await
            .assert_valid(&["conditions.0.attribute"])
            .assert_invalid_messages(&[("conditions.0.operator", message)]);
    }
    app.assert_database_count("targeting_rules", 0).await;

    app.post(RULES)
        .acting_as(&user)
        .json(json!({
            "conditions": [
                condition("id", "in_group", &["beta-testers"]),
                condition("age", "greater_than_or_equal", &["18"]),
            ],
            "value": "true",
        }))
        .await
        .assert_redirect_to("/flags/checkout-redesign");
    app.assert_database_count("targeting_rules", 1).await;

    Ok(())
}

#[laravel::test]
async fn values_must_fit_the_type(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    checkout_and_development().await?;
    schema().await?;

    for (wrong, message) in [
        (condition("age", "equals", &["ten"]), "Enter a number."),
        (condition("age", "in", &["18", "x"]), "Enter a number."),
        (condition("verified", "equals", &["yes"]), "Choose true or false."),
        (
            condition("plan", "in", &["pro", "gold"]),
            "gold isn't one of plan's values.",
        ),
        (condition("plan", "equals", &["Pro"]), "Pro isn't one of plan's values."),
    ] {
        app.post(RULES)
            .acting_as(&user)
            .json(json!({ "conditions": [wrong], "value": "true" }))
            .await
            .assert_valid(&["conditions.0.attribute", "conditions.0.operator"])
            .assert_invalid_messages(&[("conditions.0.values", message)]);
    }
    app.assert_database_count("targeting_rules", 0).await;

    app.post(RULES)
        .acting_as(&user)
        .json(json!({
            "conditions": [
                condition("age", "in", &["18", "21.5"]),
                condition("verified", "equals", &["true"]),
                condition("plan", "in", &["pro", "enterprise"]),
                condition("country", "contains", &["B"]),
            ],
            "value": "true",
        }))
        .await
        .assert_redirect_to("/flags/checkout-redesign");
    let rule = TargetingRule::query().first_or_fail().await?;
    assert_eq!(
        rule.conditions[2],
        Condition::new("plan", Operator::In, &["pro", "enterprise"])
    );

    Ok(())
}

#[laravel::test]
async fn the_hash_attribute_must_be_an_identifier(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    checkout_and_development().await?;
    schema().await?;
    let with_hash = |hash_attribute: &str| json!({ "conditions": [], "value": "true", "rollout_percentage": "25", "hash_attribute": hash_attribute });

    for (hash_attribute, message) in [
        ("country", "Choose an identifier attribute."),
        ("user_id", "user_id isn't in the attribute schema."),
        ("plan_tier", "plan_tier isn't in the attribute schema."),
    ] {
        app.post(RULES)
            .acting_as(&user)
            .json(with_hash(hash_attribute))
            .await
            .assert_invalid_messages(&[("hash_attribute", message)]);
    }
    app.assert_database_count("targeting_rules", 0).await;

    create!(Attribute::factory().string().identifier() { key: "account.id" }).await?;
    for hash_attribute in ["id", "account.id"] {
        app.post(RULES)
            .acting_as(&user)
            .json(with_hash(hash_attribute))
            .await
            .assert_redirect_to("/flags/checkout-redesign");
    }
    app.assert_database_count("targeting_rules", 2).await;

    Ok(())
}

#[laravel::test]
async fn the_rule_forms_send_the_schema(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let (_, rules) = three_rules().await?;
    schema().await?;

    for url in [RULE_FORM.to_string(), format!("{}/edit", rule_url(&rules[0]))] {
        app.get(url.as_str())
            .acting_as(&user)
            .await
            .assert_inertia()
            .has_count("attributes", 5)
            .equals("attributes.0.key", "age")
            .equals("attributes.0.data_type", "number")
            .equals("attributes.2.key", "id")
            .equals("attributes.2.identifier", true)
            .equals("attributes.3.enum_values", json!(["free", "pro", "enterprise"]))
            .equals("attributes.4.key", "verified");
    }

    Ok(())
}
