use app::actions::revisions;
use app::models::{
    Attribute, AttributeUse, Condition, DataType, Environment, Flag, FlagEnvironment, Operator, RevisionStatus,
    SavedGroup, TargetingRule, User,
};
use app::seeders;
use laravel::db::Json;
use laravel::model::{create, update};
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_factory_makes_a_string_attribute(_app: Application) -> laravel::Result<()> {
    Attribute::factory().create().await?;

    let saved = Attribute::query().first_or_fail().await?;

    assert!(
        saved
            .key
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'),
        "{} isn't a slug",
        saved.key
    );
    assert_eq!(saved.data_type, DataType::String);
    assert!(saved.enum_values.is_empty());
    assert!(!saved.identifier);
    assert!(!saved.archived);

    Ok(())
}

#[laravel::test]
async fn attribute_keys_are_unique(_app: Application) -> laravel::Result<()> {
    create!(Attribute::factory() { key: "plan" }).await?;

    let duplicate = create!(Attribute::factory() { key: "plan" }).await;

    assert!(duplicate.is_err());

    Ok(())
}

#[laravel::test]
async fn a_key_with_a_dot_saves(_app: Application) -> laravel::Result<()> {
    let attribute = create!(Attribute::factory() { key: "account.plan" }).await?;

    let saved = Attribute::find(attribute.id).await?.expect("the attribute was saved");

    assert_eq!(saved.key, "account.plan");

    Ok(())
}

#[laravel::test]
async fn each_data_type_saves_and_loads(_app: Application) -> laravel::Result<()> {
    let string = Attribute::factory().string().create().await?;
    let number = Attribute::factory().number().create().await?;
    let boolean = Attribute::factory().boolean().create().await?;
    let enumeration = Attribute::factory().enumeration(&["free", "pro"]).create().await?;

    for (attribute, data_type, json) in [
        (string, DataType::String, "string"),
        (number, DataType::Number, "number"),
        (boolean, DataType::Boolean, "boolean"),
        (enumeration, DataType::Enum, "enum"),
    ] {
        let saved = Attribute::find(attribute.id).await?.expect("the attribute was saved");
        assert_eq!(saved.data_type, data_type);
        assert_eq!(serde_json::to_value(&saved)?["data_type"], json);
    }

    Ok(())
}

#[laravel::test]
async fn an_enum_keeps_its_values_in_order(_app: Application) -> laravel::Result<()> {
    let values = Json(vec!["pro".to_owned(), "free".to_owned(), "enterprise".to_owned()]);
    let attribute = create!(Attribute::factory().enumeration(&[]) {
        key: "plan",
        enum_values: values,
    })
    .await?;

    let saved = Attribute::find(attribute.id).await?.expect("the attribute was saved");

    assert_eq!(*saved.enum_values, ["pro", "free", "enterprise"]);
    assert_eq!(
        serde_json::to_value(&saved)?["enum_values"],
        serde_json::json!(["pro", "free", "enterprise"])
    );

    Ok(())
}

#[laravel::test]
async fn identifier_and_archived_save(_app: Application) -> laravel::Result<()> {
    let attribute = Attribute::factory().identifier().archived().create().await?;

    let saved = Attribute::find(attribute.id).await?.expect("the attribute was saved");

    assert!(saved.identifier);
    assert!(saved.archived);

    Ok(())
}

#[laravel::test]
async fn the_seeder_adds_the_five_example_attributes(app: Application) -> laravel::Result<()> {
    app.seed(seeders::attributes).await;

    let attributes = Attribute::query().order_by(Attribute::id.asc()).get().await?;

    let declared: Vec<_> = attributes
        .iter()
        .map(|attribute| (attribute.key.as_str(), attribute.data_type))
        .collect();
    assert_eq!(
        declared,
        [
            ("id", DataType::String),
            ("email", DataType::String),
            ("country", DataType::String),
            ("plan", DataType::Enum),
            ("age", DataType::Number),
        ]
    );
    let plan = &attributes[3];
    assert_eq!(*plan.enum_values, ["free", "pro", "enterprise"]);
    let identifiers: Vec<_> = attributes
        .iter()
        .filter(|attribute| attribute.identifier)
        .map(|attribute| attribute.key.as_str())
        .collect();
    assert_eq!(identifiers, ["id"]);
    assert!(attributes.iter().all(|attribute| !attribute.archived));

    Ok(())
}

/// A flag with one live rule in `environment` holding `conditions`, and the rule.
async fn flag_with_rule(
    key: &str,
    environment: &Environment,
    conditions: Vec<Condition>,
) -> laravel::Result<(Flag, TargetingRule)> {
    let flag = create!(Flag::factory() { key }).await?;
    let row = create!(FlagEnvironment {
        flag: &flag,
        environment
    })
    .await?;
    let rule = create!(TargetingRule::factory() {
        flag_environment: &row,
        conditions: Json(conditions),
    })
    .await?;

    Ok((Flag::find_or_fail(flag.id).await?, rule))
}

/// Opens the flag's draft and returns its copy of `rule`.
async fn draft_copy(flag: &Flag, environment: &Environment, rule: &TargetingRule) -> laravel::Result<TargetingRule> {
    let user = User::factory().create().await?;
    let draft = revisions::draft(flag, &user).await?;

    revisions::copy_in(&draft, environment, rule).await
}

async fn set_conditions(rule: &TargetingRule, conditions: Vec<Condition>) -> laravel::Result<()> {
    let mut rule = rule.clone();
    update!(rule {
        conditions: Json(conditions)
    })
    .await?;

    Ok(())
}

#[laravel::test]
async fn uses_count_live_and_draft_rules_and_groups(_app: Application) -> laravel::Result<()> {
    let production = create!(Environment::factory() { key: "production" }).await?;
    let plan = || Condition::new("plan", Operator::Equals, &["pro"]);

    // Live and copied into a draft: one rule each for `plan` and `country`.
    let (checkout, rule) = flag_with_rule(
        "checkout-redesign",
        &production,
        vec![plan(), Condition::new("country", Operator::In, &["BR", "PT"])],
    )
    .await?;
    draft_copy(&checkout, &production, &rule).await?;
    // Live on `country`, while its draft copy moved to `age`.
    let (pricing, rule) = flag_with_rule(
        "new-pricing",
        &production,
        vec![Condition::new("country", Operator::Equals, &["BR"])],
    )
    .await?;
    let copy = draft_copy(&pricing, &production, &rule).await?;
    set_conditions(&copy, vec![Condition::new("age", Operator::GreaterThan, &["17"])]).await?;
    // A rollout names its hash attribute; a rule without one doesn't.
    let (_banner, rule) = flag_with_rule("beta-banner", &production, vec![plan()]).await?;
    let mut rollout = rule.clone();
    update!(rollout {
        rollout_percentage: Some(25),
        hash_attribute: "account_id",
    })
    .await?;
    // A group operator reads its attribute; a condition group's operator doesn't.
    flag_with_rule(
        "staff-tools",
        &production,
        vec![
            Condition::new("id", Operator::InGroup, &["beta-testers"]),
            Condition::new("", Operator::MatchesGroup, &["internal-staff"]),
        ],
    )
    .await?;
    // A discarded draft counts for nothing.
    let (old, rule) = flag_with_rule("old-banner", &production, vec![]).await?;
    let copy = draft_copy(&old, &production, &rule).await?;
    set_conditions(&copy, vec![Condition::new("email", Operator::Contains, &["@x.com"])]).await?;
    let mut draft = revisions::open_draft(&old).await?.expect("a draft");
    update!(draft {
        status: RevisionStatus::Discarded
    })
    .await?;
    // Groups: an ID list names its attribute, a condition group its conditions'.
    create!(SavedGroup::factory().ids() { key: "beta-testers", attribute: "id" }).await?;
    create!(SavedGroup::factory().ids() { key: "accounts", attribute: "account_id" }).await?;
    SavedGroup::factory().conditions().create().await?;

    let uses = AttributeUse::all().await?;

    let counts: Vec<(&str, usize, usize)> = uses
        .iter()
        .map(|(key, counts)| (key.as_str(), counts.rules, counts.groups))
        .collect();
    assert_eq!(
        counts,
        [
            ("account_id", 1, 1),
            ("age", 1, 0),
            ("country", 2, 0),
            ("email", 0, 1),
            ("id", 1, 1),
            ("plan", 2, 0),
        ]
    );
    assert_eq!(AttributeUse::of("plan").await?, AttributeUse { rules: 2, groups: 0 });
    let unused = AttributeUse::of("nobody").await?;
    assert!(unused.is_unused());
    assert!(!AttributeUse::of("email").await?.is_unused());

    Ok(())
}
