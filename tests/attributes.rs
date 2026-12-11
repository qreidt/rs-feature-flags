use app::actions::revisions;
use app::models::{
    Attribute, AttributeUse, AuditEvent, Condition, DataType, Environment, Flag, FlagEnvironment, Operator,
    RevisionStatus, SavedGroup, TargetingRule, User,
};
use app::seeders;
use laravel::db::Json;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use serde_json::json;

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

async fn find(key: &str) -> laravel::Result<Attribute> {
    Attribute::query().filter(Attribute::key.eq(key)).first_or_fail().await
}

async fn last_event() -> laravel::Result<AuditEvent> {
    AuditEvent::query()
        .order_by(AuditEvent::id.desc())
        .first_or_fail()
        .await
}

async fn plan_attribute() -> laravel::Result<Attribute> {
    create!(Attribute::factory().enumeration(&["free", "pro", "enterprise"]) {
        key: "plan",
        description: "Billing plan.",
    })
    .await
}

#[laravel::test]
async fn a_guest_is_sent_from_every_route_to_sign_in(app: Application) -> laravel::Result<()> {
    plan_attribute().await?;

    app.get("/attributes").await.assert_redirect_to("/login");
    app.get("/attributes/create").await.assert_redirect_to("/login");
    app.get("/attributes/plan/edit").await.assert_redirect_to("/login");
    app.post("/attributes")
        .form([("key", "country"), ("data_type", "string")])
        .await
        .assert_redirect_to("/login");
    app.put("/attributes/plan")
        .form([("description", "Changed"), ("enum_values", "free")])
        .await
        .assert_redirect_to("/login");
    app.delete("/attributes/plan").await.assert_redirect_to("/login");

    app.assert_database_count("attributes", 1).await;
    assert_eq!(find("plan").await?.description.as_deref(), Some("Billing plan."));

    Ok(())
}

#[laravel::test]
async fn the_list_sends_every_attribute_with_its_uses(app: Application) -> laravel::Result<()> {
    let viewer = User::factory().viewer().create().await?;
    plan_attribute().await?;
    create!(Attribute::factory().string().identifier() { key: "id" }).await?;
    create!(Attribute::factory().enumeration(&["gold"]).archived() { key: "plan_tier" }).await?;
    let production = create!(Environment::factory() { key: "production" }).await?;
    flag_with_rule(
        "checkout-redesign",
        &production,
        vec![Condition::new("plan", Operator::In, &["pro", "enterprise"])],
    )
    .await?;
    create!(SavedGroup::factory().ids() { key: "beta-testers", attribute: "id" }).await?;

    app.get("/attributes")
        .acting_as(&viewer)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Attributes/Index")
        .has_count("attributes", 3)
        .equals("attributes.0.key", "id")
        .equals("attributes.0.data_type", "string")
        .equals("attributes.0.identifier", true)
        .equals("attributes.0.rules", 0)
        .equals("attributes.0.groups", 1)
        .equals("attributes.1.key", "plan")
        .equals("attributes.1.data_type", "enum")
        .equals("attributes.1.enum_values", json!(["free", "pro", "enterprise"]))
        .equals("attributes.1.description", "Billing plan.")
        .equals("attributes.1.rules", 1)
        .equals("attributes.1.groups", 0)
        .equals("attributes.2.key", "plan_tier")
        .equals("attributes.2.archived", true);

    Ok(())
}

#[laravel::test]
async fn creating_an_enum_keeps_its_values_in_order(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;

    app.get("/attributes/create")
        .acting_as(&editor)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Attributes/Create");
    app.post("/attributes")
        .acting_as(&editor)
        .form([
            ("key", "plan"),
            ("data_type", "enum"),
            ("enum_values", " pro\nfree\r\n\n pro \nenterprise\n"),
            ("description", "Billing plan."),
        ])
        .await
        .assert_redirect_to("/attributes");

    let attribute = find("plan").await?;
    assert_eq!(attribute.data_type, DataType::Enum);
    assert_eq!(*attribute.enum_values, ["pro", "free", "enterprise"]);
    assert_eq!(attribute.description.as_deref(), Some("Billing plan."));
    assert!(!attribute.identifier, "an unticked switch isn't sent");
    assert!(!attribute.archived);

    let event = last_event().await?;
    assert_eq!(event.action, "attribute.created");
    assert_eq!(event.subject_type, "attribute");
    assert_eq!(event.subject_id, attribute.id);
    assert_eq!(event.subject_label, "plan");
    assert_eq!(event.user_id, Some(editor.id));
    assert_eq!(event.details, json!({ "data_type": "enum" }));

    Ok(())
}

#[laravel::test]
async fn values_are_ignored_for_other_types(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    app.post("/attributes")
        .acting_as(&admin)
        .form([
            ("key", "account_id"),
            ("data_type", "string"),
            ("enum_values", "free\npro"),
            ("identifier", "on"),
        ])
        .await
        .assert_redirect_to("/attributes");

    let attribute = find("account_id").await?;
    assert_eq!(attribute.data_type, DataType::String);
    assert!(attribute.enum_values.is_empty());
    assert!(attribute.identifier);
    assert_eq!(attribute.description, None);

    Ok(())
}

#[laravel::test]
async fn bad_input_is_rejected(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    plan_attribute().await?;
    let string = |key: &str| json!({ "key": key, "data_type": "string" });

    let long_key = "a".repeat(65);
    for (key, message) in [
        ("1st", "must start with a letter or underscore"),
        (".plan", "must start with a letter or underscore"),
        ("plan tier", "letters, digits, dashes, underscores and dots"),
        ("create", "The key create is reserved."),
        ("plan", "already been taken"),
        ("", "required"),
        (long_key.as_str(), "64"),
    ] {
        app.post("/attributes")
            .acting_as(&admin)
            .json(string(key))
            .await
            .assert_invalid_messages(&[("key", message)]);
    }

    let too_many = (0..=100).map(|n| format!("v{n}")).collect::<Vec<_>>().join("\n");
    let long_value = "a".repeat(101);
    for (values, message) in [
        (" \n \n".to_owned(), "Enter at least one value."),
        (too_many, "Enter at most 100 values."),
        (long_value, "Each value may have at most 100 characters."),
    ] {
        app.post("/attributes")
            .acting_as(&admin)
            .json(json!({ "key": "tier", "data_type": "enum", "enum_values": values }))
            .await
            .assert_invalid_messages(&[("enum_values", message)]);
    }
    app.post("/attributes")
        .acting_as(&admin)
        .json(json!({ "key": "tier", "data_type": "enum" }))
        .await
        .assert_invalid_messages(&[("enum_values", "Enter at least one value.")]);

    app.post("/attributes")
        .acting_as(&admin)
        .json(json!({ "key": "tier" }))
        .await
        .assert_invalid_messages(&[("data_type", "required")]);
    app.post("/attributes")
        .acting_as(&admin)
        .json(json!({ "key": "tier", "data_type": "date" }))
        .await
        .assert_invalid(&["data_type"]);

    app.assert_database_count("attributes", 1).await;

    Ok(())
}

#[laravel::test]
async fn a_dotted_key_works_in_every_route(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;

    app.post("/attributes")
        .acting_as(&editor)
        .form([("key", "account.plan"), ("data_type", "string")])
        .await
        .assert_redirect_to("/attributes");
    app.get("/attributes/account.plan/edit")
        .acting_as(&editor)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("attribute.key", "account.plan");
    app.put("/attributes/account.plan")
        .acting_as(&editor)
        .form([("description", "The account's plan.")])
        .await
        .assert_redirect_to("/attributes");
    assert_eq!(
        find("account.plan").await?.description.as_deref(),
        Some("The account's plan.")
    );
    app.delete("/attributes/account.plan")
        .acting_as(&editor)
        .await
        .assert_redirect_to("/attributes");
    app.assert_database_count("attributes", 0).await;

    Ok(())
}

#[laravel::test]
async fn viewers_cant_write_and_editors_can(app: Application) -> laravel::Result<()> {
    let viewer = User::factory().viewer().create().await?;
    let editor = User::factory().editor().create().await?;
    plan_attribute().await?;

    app.get("/attributes").acting_as(&viewer).await.assert_ok();
    app.get("/attributes/create")
        .acting_as(&viewer)
        .await
        .assert_forbidden();
    app.post("/attributes")
        .acting_as(&viewer)
        .form([("key", "country"), ("data_type", "string")])
        .await
        .assert_forbidden();
    app.put("/attributes/plan")
        .acting_as(&viewer)
        .form([("description", "Changed"), ("enum_values", "free")])
        .await
        .assert_forbidden();
    app.delete("/attributes/plan")
        .acting_as(&viewer)
        .await
        .assert_forbidden();
    app.assert_database_count("attributes", 1).await;
    assert_eq!(*find("plan").await?.enum_values, ["free", "pro", "enterprise"]);

    app.post("/attributes")
        .acting_as(&editor)
        .form([("key", "country"), ("data_type", "string")])
        .await
        .assert_redirect_to("/attributes");
    app.put("/attributes/plan")
        .acting_as(&editor)
        .form([("description", "Changed"), ("enum_values", "free")])
        .await
        .assert_redirect_to("/attributes");
    app.delete("/attributes/plan")
        .acting_as(&editor)
        .await
        .assert_redirect_to("/attributes");
    app.assert_database_count("attributes", 1).await;

    Ok(())
}

#[laravel::test]
async fn the_edit_page_goes_to_every_role(app: Application) -> laravel::Result<()> {
    let viewer = User::factory().viewer().create().await?;
    plan_attribute().await?;
    create!(SavedGroup::factory().conditions() {
        key: "pro-users",
        conditions: Json(vec![Condition::new("plan", Operator::Equals, &["pro"])]),
    })
    .await?;

    app.get("/attributes/plan/edit")
        .acting_as(&viewer)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Attributes/Edit")
        .equals("attribute.key", "plan")
        .equals("attribute.data_type", "enum")
        .equals("attribute.enum_values", json!(["free", "pro", "enterprise"]))
        .equals("uses", json!({ "rules": 0, "groups": 1 }));
    app.get("/attributes/nobody/edit")
        .acting_as(&viewer)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn updating_keeps_the_key_and_type_and_records_what_changed(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let attribute = plan_attribute().await?;

    app.put("/attributes/plan")
        .acting_as(&editor)
        .json(json!({
            "key": "tier",
            "data_type": "string",
            "description": "",
            "enum_values": "free\npro\nteam",
            "identifier": true,
        }))
        .await
        .assert_redirect_to("/attributes");

    let saved = Attribute::find_or_fail(attribute.id).await?;
    assert_eq!(saved.key, "plan");
    assert_eq!(saved.data_type, DataType::Enum);
    assert_eq!(saved.description, None);
    assert_eq!(*saved.enum_values, ["free", "pro", "team"]);
    assert!(saved.identifier);
    assert!(!saved.archived, "a form save leaves archived alone");

    let event = last_event().await?;
    assert_eq!(event.action, "attribute.updated");
    assert_eq!(event.subject_label, "plan");
    assert_eq!(
        event.details,
        json!({
            "description": { "from": "Billing plan.", "to": null },
            "enum_values": { "from": ["free", "pro", "enterprise"], "to": ["free", "pro", "team"] },
            "identifier": { "from": false, "to": true },
        })
    );

    // Saving the same again records nothing.
    let events = AuditEvent::query().count().await?;
    app.put("/attributes/plan")
        .acting_as(&editor)
        .json(json!({ "enum_values": "free\npro\nteam", "identifier": true }))
        .await
        .assert_redirect_to("/attributes");
    assert_eq!(AuditEvent::query().count().await?, events);

    app.put("/attributes/plan")
        .acting_as(&editor)
        .json(json!({ "enum_values": "" }))
        .await
        .assert_invalid_messages(&[("enum_values", "Enter at least one value.")]);

    Ok(())
}

#[laravel::test]
async fn archiving_and_unarchiving_record_their_events(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let attribute = plan_attribute().await?;
    let saved_values = json!({
        "description": "Billing plan.",
        "enum_values": "free\npro\nenterprise",
    });

    let mut archive = saved_values.clone();
    archive["archived"] = json!(true);
    app.put("/attributes/plan")
        .acting_as(&editor)
        .json(archive)
        .await
        .assert_redirect_to("/attributes");
    assert!(Attribute::find_or_fail(attribute.id).await?.archived);
    let event = last_event().await?;
    assert_eq!(event.action, "attribute.archived");
    assert_eq!(event.details, json!({}));
    assert_eq!(AuditEvent::query().count().await?, 1, "nothing else changed");

    // The form's own save doesn't send `archived`, so it stays archived.
    app.put("/attributes/plan")
        .acting_as(&editor)
        .json(saved_values.clone())
        .await
        .assert_redirect_to("/attributes");
    assert!(Attribute::find_or_fail(attribute.id).await?.archived);

    let mut unarchive = saved_values;
    unarchive["archived"] = json!(false);
    app.put("/attributes/plan")
        .acting_as(&editor)
        .json(unarchive)
        .await
        .assert_redirect_to("/attributes");
    assert!(!Attribute::find_or_fail(attribute.id).await?.archived);
    assert_eq!(last_event().await?.action, "attribute.unarchived");

    Ok(())
}

#[laravel::test]
async fn an_attribute_in_use_cant_be_deleted(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let attribute = plan_attribute().await?;
    let production = create!(Environment::factory() { key: "production" }).await?;
    let (_flag, rule) = flag_with_rule(
        "checkout-redesign",
        &production,
        vec![Condition::new("plan", Operator::Equals, &["pro"])],
    )
    .await?;
    let group = create!(SavedGroup::factory().conditions() {
        key: "pro-users",
        conditions: Json(vec![Condition::new("plan", Operator::Equals, &["pro"])]),
    })
    .await?;

    app.delete("/attributes/plan")
        .acting_as(&editor)
        .await
        .assert_invalid_messages(&[("attribute", "1 rule and 1 saved group use it. Archive it instead.")]);
    assert!(Attribute::find(attribute.id).await?.is_some());

    set_conditions(&rule, vec![Condition::new("country", Operator::Equals, &["BR"])]).await?;
    group.delete().await?;
    app.delete("/attributes/plan")
        .acting_as(&editor)
        .await
        .assert_redirect_to("/attributes");
    assert!(Attribute::find(attribute.id).await?.is_none());

    let event = last_event().await?;
    assert_eq!(event.action, "attribute.deleted");
    assert_eq!(event.subject_label, "plan");
    assert_eq!(event.details, json!({}));

    Ok(())
}

#[laravel::test]
async fn each_type_allows_its_operators_and_values(_app: Application) -> laravel::Result<()> {
    use Operator::*;

    let string = create!(Attribute::factory().string() { key: "country" }).await?;
    let number = create!(Attribute::factory().number() { key: "age" }).await?;
    let boolean = create!(Attribute::factory().boolean() { key: "verified" }).await?;
    let plan = create!(Attribute::factory().enumeration(&["free", "pro"]) { key: "plan" }).await?;
    let id = create!(Attribute::factory().string().identifier() { key: "id" }).await?;
    create!(Attribute::factory().archived() { key: "plan_tier" }).await?;

    let allowed = |attribute: &Attribute| {
        [
            Equals,
            NotEquals,
            In,
            NotIn,
            Contains,
            GreaterThan,
            GreaterThanOrEqual,
            LessThan,
            LessThanOrEqual,
            InGroup,
            NotInGroup,
            MatchesGroup,
            NotMatchesGroup,
        ]
        .into_iter()
        .filter(|&operator| attribute.allows(operator))
        .collect::<Vec<_>>()
    };
    let groups = [MatchesGroup, NotMatchesGroup];

    assert_eq!(
        allowed(&string),
        [&[Equals, NotEquals, In, NotIn, Contains][..], &groups].concat()
    );
    assert_eq!(
        allowed(&number),
        [
            &[
                Equals,
                NotEquals,
                In,
                NotIn,
                GreaterThan,
                GreaterThanOrEqual,
                LessThan,
                LessThanOrEqual
            ][..],
            &groups
        ]
        .concat()
    );
    assert_eq!(allowed(&boolean), [&[Equals, NotEquals][..], &groups].concat());
    assert_eq!(allowed(&plan), [&[Equals, NotEquals, In, NotIn][..], &groups].concat());
    assert_eq!(
        allowed(&id),
        [
            &[Equals, NotEquals, In, NotIn, Contains, InGroup, NotInGroup][..],
            &groups
        ]
        .concat()
    );

    assert_eq!(string.value_error("anything"), None);
    assert_eq!(number.value_error("2.5"), None);
    assert_eq!(number.value_error("-3"), None);
    assert_eq!(number.value_error("ten").as_deref(), Some("Enter a number."));
    assert_eq!(boolean.value_error("true"), None);
    assert_eq!(boolean.value_error("false"), None);
    assert_eq!(boolean.value_error("yes").as_deref(), Some("Choose true or false."));
    assert_eq!(plan.value_error("pro"), None);
    assert_eq!(
        plan.value_error("gold").as_deref(),
        Some("gold isn't one of plan's values.")
    );

    assert_eq!(DataType::Number.words(), "a number");
    assert_eq!(DataType::Enum.words(), "an enum");

    let schema: Vec<String> = Attribute::schema()
        .await?
        .into_iter()
        .map(|attribute| attribute.key)
        .collect();
    assert_eq!(
        schema,
        ["age", "country", "id", "plan", "verified"],
        "unarchived, by key"
    );

    Ok(())
}
