use app::actions::revisions;
use app::models::{
    Attribute, AuditEvent, Condition, Environment, Flag, FlagEnvironment, FlagRevision, GroupKind, Operator,
    RevisionStatus, SavedGroup, TargetingRule, User,
};
use app::seeders;
use laravel::db::Json;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use serde_json::json;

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

async fn find(key: &str) -> laravel::Result<SavedGroup> {
    SavedGroup::query()
        .filter(SavedGroup::key.eq(key))
        .first_or_fail()
        .await
}

async fn last_event() -> laravel::Result<AuditEvent> {
    AuditEvent::query()
        .order_by(AuditEvent::id.desc())
        .first_or_fail()
        .await
}

async fn beta_testers() -> laravel::Result<SavedGroup> {
    let ids = Json((1..=5).map(|n| format!("u_{n}")).collect::<Vec<_>>());
    create!(SavedGroup::factory() {
        key: "beta-testers",
        name: "Beta testers",
        ids,
    })
    .await
}

#[laravel::test]
async fn a_guest_is_sent_from_every_route_to_sign_in(app: Application) -> laravel::Result<()> {
    beta_testers().await?;

    app.get("/saved-groups").await.assert_redirect_to("/login");
    app.get("/saved-groups/create").await.assert_redirect_to("/login");
    app.get("/saved-groups/beta-testers/edit")
        .await
        .assert_redirect_to("/login");
    app.post("/saved-groups")
        .form([("key", "staff"), ("name", "Staff"), ("kind", "ids"), ("ids", "u_1")])
        .await
        .assert_redirect_to("/login");
    app.put("/saved-groups/beta-testers")
        .form([("name", "Testers"), ("ids", "u_1")])
        .await
        .assert_redirect_to("/login");
    app.delete("/saved-groups/beta-testers")
        .await
        .assert_redirect_to("/login");

    app.assert_database_count("saved_groups", 1).await;
    assert_eq!(find("beta-testers").await?.name, "Beta testers");

    Ok(())
}

#[laravel::test]
async fn groups_are_listed_by_name_with_their_sizes_and_no_ids(app: Application) -> laravel::Result<()> {
    let viewer = User::factory().viewer().create().await?;
    beta_testers().await?;
    SavedGroup::factory().conditions().create().await?;
    create!(SavedGroup::factory().conditions() { key: "internal-staff", name: "Internal staff" }).await?;
    let accounts = Json(vec!["a_1".to_owned(), "a_2".to_owned()]);
    create!(SavedGroup::factory() {
        key: "enterprise-accounts",
        name: "Enterprise accounts",
        attribute: "account_id",
        ids: accounts,
    })
    .await?;

    let groups = app
        .get("/saved-groups")
        .acting_as(&viewer)
        .await
        .assert_ok()
        .assert_inertia()
        .component("SavedGroups/Index")
        .has_count("groups", 4)
        .equals("groups.0.key", "beta-testers")
        .equals("groups.0.kind", "ids")
        .equals("groups.0.attribute", "id")
        .equals("groups.0.id_count", 5)
        .equals("groups.0.condition_count", 0)
        .equals("groups.1.key", "enterprise-accounts")
        .equals("groups.1.attribute", "account_id")
        .equals("groups.1.id_count", 2)
        .missing("groups.0.ids")
        .missing("groups.0.conditions")
        .page()
        .props["groups"]
        .clone();
    let staff = groups
        .as_array()
        .and_then(|groups| groups.iter().find(|group| group["key"] == "internal-staff"))
        .cloned()
        .expect("internal-staff is listed");
    assert_eq!(staff["kind"], "conditions");
    assert_eq!(staff["condition_count"], 1);
    assert_eq!(staff["id_count"], 0);

    Ok(())
}

#[laravel::test]
async fn creating_an_id_group_trims_and_drops_repeats(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;

    app.get("/saved-groups/create")
        .acting_as(&editor)
        .await
        .assert_ok()
        .assert_inertia()
        .component("SavedGroups/Create");
    app.post("/saved-groups")
        .acting_as(&editor)
        .form([
            ("key", "beta-testers"),
            ("name", "Beta testers"),
            ("description", "People trying features first."),
            ("kind", "ids"),
            ("attribute", "id"),
            ("ids", " u_1\nu_2, u_3\r\n\nu_2 ,u_4,,\n u_1 "),
        ])
        .await
        .assert_redirect_to("/saved-groups");

    let group = find("beta-testers").await?;
    assert_eq!(group.name, "Beta testers");
    assert_eq!(group.description.as_deref(), Some("People trying features first."));
    assert_eq!(group.kind, GroupKind::Ids);
    assert_eq!(group.attribute, "id");
    assert_eq!(*group.ids, ["u_1", "u_2", "u_3", "u_4"]);
    assert!(group.conditions.is_empty());

    let event = last_event().await?;
    assert_eq!(event.action, "saved_group.created");
    assert_eq!(event.subject_type, "saved_group");
    assert_eq!(event.subject_id, group.id);
    assert_eq!(event.subject_label, "beta-testers");
    assert_eq!(event.user_id, Some(editor.id));
    assert_eq!(event.details, json!({ "kind": "ids" }));

    Ok(())
}

#[laravel::test]
async fn creating_a_condition_group_saves_its_conditions_and_no_ids(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    app.post("/saved-groups")
        .acting_as(&admin)
        .json(json!({
            "key": "internal-staff",
            "name": "Internal staff",
            "kind": "conditions",
            "attribute": "account_id",
            "ids": "u_1",
            "conditions": [
                { "attribute": "email", "operator": "contains", "values": ["@example.com"] },
                { "attribute": "age", "operator": "greater_than_or_equal", "values": ["18"] },
            ],
        }))
        .await
        .assert_redirect_to("/saved-groups");

    let group = find("internal-staff").await?;
    assert_eq!(group.kind, GroupKind::Conditions);
    assert_eq!(
        *group.conditions,
        [
            Condition::new("email", Operator::Contains, &["@example.com"]),
            Condition::new("age", Operator::GreaterThanOrEqual, &["18"]),
        ]
    );
    assert!(group.ids.is_empty(), "a condition group keeps no IDs");
    assert_eq!(group.attribute, "id", "a condition group has no attribute of its own");

    Ok(())
}

#[laravel::test]
async fn bad_input_is_rejected(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    beta_testers().await?;
    let ids =
        |key: &str, ids: String| json!({ "key": key, "name": "Group", "kind": "ids", "attribute": "id", "ids": ids });

    let long_key = "a".repeat(65);
    let keys = [
        ("Beta", "lowercase letters"),
        ("1-beta", "start with a letter"),
        ("create", "The key create is reserved."),
        ("beta-testers", "already been taken"),
        ("", "required"),
        (long_key.as_str(), "64"),
    ];
    for (key, message) in keys {
        app.post("/saved-groups")
            .acting_as(&admin)
            .json(ids(key, "u_1".to_owned()))
            .await
            .assert_invalid_messages(&[("key", message)]);
    }

    let too_many = (0..=10_000).map(|n| format!("u_{n}")).collect::<Vec<_>>().join("\n");
    let long_id = "a".repeat(256);
    for (text, message) in [
        (too_many, "Enter at most 10,000 IDs. This list has 10,001."),
        (" \n , ".to_owned(), "Enter at least one ID."),
        (long_id, "Each ID may have at most 255 characters."),
    ] {
        app.post("/saved-groups")
            .acting_as(&admin)
            .json(ids("staff", text))
            .await
            .assert_invalid_messages(&[("ids", message)]);
    }

    let cases = [
        (
            json!({ "key": "staff", "name": "", "kind": "ids", "ids": "u_1" }),
            "name",
            "required",
        ),
        (
            json!({ "key": "staff", "name": "Staff", "kind": "people", "ids": "u_1" }),
            "kind",
            "",
        ),
        (
            json!({ "key": "staff", "name": "Staff", "ids": "u_1" }),
            "kind",
            "required",
        ),
        (
            json!({ "key": "staff", "name": "Staff", "kind": "ids", "attribute": "", "ids": "u_1" }),
            "attribute",
            "required",
        ),
        (
            json!({ "key": "staff", "name": "Staff", "kind": "ids", "attribute": "1st", "ids": "u_1" }),
            "attribute",
            "must start with a letter or underscore",
        ),
        (
            json!({ "key": "staff", "name": "Staff", "kind": "conditions", "conditions": [] }),
            "conditions",
            "Add at least one condition.",
        ),
        (
            json!({ "key": "staff", "name": "Staff", "kind": "conditions", "conditions": [
                { "attribute": "", "operator": "equals", "values": ["x"] },
            ] }),
            "conditions.0.attribute",
            "required",
        ),
        (
            json!({ "key": "staff", "name": "Staff", "kind": "conditions", "conditions": [
                { "attribute": "age", "operator": "greater_than", "values": ["old"] },
            ] }),
            "conditions.0.values",
            "Enter a number.",
        ),
    ];
    for (body, field, message) in cases {
        let response = app.post("/saved-groups").acting_as(&admin).json(body).await;
        if message.is_empty() {
            response.assert_invalid(&[field]);
        } else {
            response.assert_invalid_messages(&[(field, message)]);
        }
    }

    app.assert_database_count("saved_groups", 1).await;

    Ok(())
}

#[laravel::test]
async fn a_groups_conditions_cant_use_another_group(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    beta_testers().await?;
    create!(SavedGroup::factory().conditions() { key: "internal-staff" }).await?;

    for (operator, group) in [
        ("in_group", "beta-testers"),
        ("not_in_group", "beta-testers"),
        ("matches_group", "internal-staff"),
        ("not_matches_group", "internal-staff"),
    ] {
        app.post("/saved-groups")
            .acting_as(&editor)
            .json(json!({
                "key": "staff",
                "name": "Staff",
                "kind": "conditions",
                "conditions": [
                    { "attribute": "email", "operator": "contains", "values": ["@example.com"] },
                    { "attribute": "id", "operator": operator, "values": [group] },
                ],
            }))
            .await
            .assert_invalid_messages(&[("conditions", "A group's conditions can't use another group.")]);
    }
    app.assert_database_count("saved_groups", 2).await;

    Ok(())
}

#[laravel::test]
async fn viewers_cant_write_and_editors_can(app: Application) -> laravel::Result<()> {
    let viewer = User::factory().viewer().create().await?;
    let editor = User::factory().editor().create().await?;
    beta_testers().await?;

    app.get("/saved-groups").acting_as(&viewer).await.assert_ok();
    app.get("/saved-groups/create")
        .acting_as(&viewer)
        .await
        .assert_forbidden();
    app.post("/saved-groups")
        .acting_as(&viewer)
        .form([("key", "staff"), ("name", "Staff"), ("kind", "ids"), ("ids", "u_1")])
        .await
        .assert_forbidden();
    app.put("/saved-groups/beta-testers")
        .acting_as(&viewer)
        .form([("name", "Testers"), ("attribute", "id"), ("ids", "u_1")])
        .await
        .assert_forbidden();
    app.delete("/saved-groups/beta-testers")
        .acting_as(&viewer)
        .await
        .assert_forbidden();
    app.assert_database_count("saved_groups", 1).await;
    assert_eq!(find("beta-testers").await?.name, "Beta testers");

    app.put("/saved-groups/beta-testers")
        .acting_as(&editor)
        .form([("name", "Testers"), ("attribute", "id"), ("ids", "u_1")])
        .await
        .assert_redirect_to("/saved-groups");
    app.delete("/saved-groups/beta-testers")
        .acting_as(&editor)
        .await
        .assert_redirect_to("/saved-groups");
    app.assert_database_count("saved_groups", 0).await;

    Ok(())
}

#[laravel::test]
async fn the_edit_page_sends_the_group_and_its_uses_to_every_role(app: Application) -> laravel::Result<()> {
    let viewer = User::factory().viewer().create().await?;
    beta_testers().await?;

    app.get("/saved-groups/beta-testers/edit")
        .acting_as(&viewer)
        .await
        .assert_ok()
        .assert_inertia()
        .component("SavedGroups/Edit")
        .equals("group.key", "beta-testers")
        .equals("group.name", "Beta testers")
        .equals("group.kind", "ids")
        .equals("group.ids", json!(["u_1", "u_2", "u_3", "u_4", "u_5"]))
        .has_count("uses", 0);
    app.get("/saved-groups/nobody/edit")
        .acting_as(&viewer)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn updating_keeps_the_key_and_kind_and_records_what_changed(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let group = beta_testers().await?;

    app.put("/saved-groups/beta-testers")
        .acting_as(&editor)
        .json(json!({
            "key": "testers",
            "kind": "conditions",
            "name": "Testers",
            "description": "",
            "attribute": "account_id",
            "ids": "u_1, u_2\nu_9\nu_10",
            "conditions": [{ "attribute": "email", "operator": "contains", "values": ["@example.com"] }],
        }))
        .await
        .assert_redirect_to("/saved-groups");

    let saved = SavedGroup::find_or_fail(group.id).await?;
    assert_eq!(saved.key, "beta-testers");
    assert_eq!(saved.kind, GroupKind::Ids);
    assert_eq!(saved.name, "Testers");
    assert_eq!(saved.description, None);
    assert_eq!(saved.attribute, "account_id");
    assert_eq!(*saved.ids, ["u_1", "u_2", "u_9", "u_10"]);
    assert!(saved.conditions.is_empty(), "an ID group ignores conditions");

    let event = last_event().await?;
    assert_eq!(event.action, "saved_group.updated");
    assert_eq!(event.subject_label, "beta-testers");
    assert_eq!(
        event.details,
        json!({
            "name": { "from": "Beta testers", "to": "Testers" },
            "description": { "from": group.description, "to": null },
            "attribute": { "from": "id", "to": "account_id" },
            "ids": { "added": 2, "removed": 3 },
        })
    );

    // Saving the same again records nothing.
    let events = AuditEvent::query().count().await?;
    app.put("/saved-groups/beta-testers")
        .acting_as(&editor)
        .form([
            ("name", "Testers"),
            ("attribute", "account_id"),
            ("ids", "u_1\nu_2\nu_9\nu_10"),
        ])
        .await
        .assert_redirect_to("/saved-groups");
    assert_eq!(AuditEvent::query().count().await?, events);

    Ok(())
}

#[laravel::test]
async fn editing_a_condition_group_validates_its_conditions(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let group = create!(SavedGroup::factory().conditions() { key: "internal-staff" }).await?;

    app.put("/saved-groups/internal-staff")
        .acting_as(&editor)
        .json(json!({ "name": "Staff", "conditions": [] }))
        .await
        .assert_invalid_messages(&[("conditions", "Add at least one condition.")]);
    app.put("/saved-groups/internal-staff")
        .acting_as(&editor)
        .json(json!({
            "name": "Staff",
            "ids": "u_1",
            "conditions": [{ "attribute": "plan", "operator": "in", "values": ["pro", "team"] }],
        }))
        .await
        .assert_redirect_to("/saved-groups");

    let saved = SavedGroup::find_or_fail(group.id).await?;
    assert_eq!(
        *saved.conditions,
        [Condition::new("plan", Operator::In, &["pro", "team"])]
    );
    assert!(saved.ids.is_empty(), "a condition group ignores IDs");
    let details = last_event().await?.details;
    assert_eq!(details["conditions"]["to"][0]["attribute"], "plan");

    Ok(())
}

/// Gives a rule one condition on `id`.
async fn use_group(rule: &TargetingRule, operator: Operator, values: &[&str]) -> laravel::Result<()> {
    let mut rule = rule.clone();
    update!(rule {
        conditions: Json(vec![Condition::new("id", operator, values)])
    })
    .await?;

    Ok(())
}

/// A flag with a live rule in `environment`, and the rule.
async fn flag_with_rule(key: &str, environment: &Environment) -> laravel::Result<(Flag, TargetingRule)> {
    let flag = create!(Flag::factory() { key }).await?;
    let row = create!(FlagEnvironment {
        flag: &flag,
        environment
    })
    .await?;
    let rule = create!(TargetingRule::factory() { flag_environment: &row }).await?;

    Ok((Flag::find_or_fail(flag.id).await?, rule))
}

/// Opens the flag's draft and returns its copy of `rule`.
async fn draft_copy(flag: &Flag, environment: &Environment, rule: &TargetingRule) -> laravel::Result<TargetingRule> {
    let user = User::factory().create().await?;
    let draft = revisions::draft(flag, &user).await?;

    revisions::copy_in(&draft, environment, rule).await
}

#[laravel::test]
async fn used_by_lists_live_and_draft_rules_only(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    beta_testers().await?;
    let staging = create!(Environment::factory() { key: "staging" }).await?;
    let production = create!(Environment::factory() { key: "production" }).await?;

    // Live and in its draft.
    let (checkout, rule) = flag_with_rule("checkout-redesign", &production).await?;
    let copy = draft_copy(&checkout, &production, &rule).await?;
    use_group(&rule, Operator::InGroup, &["beta-testers"]).await?;
    use_group(&copy, Operator::InGroup, &["beta-testers"]).await?;
    // In the draft only.
    let (pricing, rule) = flag_with_rule("new-pricing", &staging).await?;
    let copy = draft_copy(&pricing, &staging, &rule).await?;
    use_group(&copy, Operator::NotInGroup, &["beta-testers"]).await?;
    // Live only, in another environment of the same flag.
    let row = create!(FlagEnvironment {
        flag: &pricing,
        environment: &production
    })
    .await?;
    let live_only = create!(TargetingRule::factory() { flag_environment: &row }).await?;
    use_group(&live_only, Operator::InGroup, &["beta-testers"]).await?;
    // A discarded draft, a plain `in` with the key as a value, and another group.
    let (old, rule) = flag_with_rule("old-banner", &staging).await?;
    let copy = draft_copy(&old, &staging, &rule).await?;
    use_group(&copy, Operator::InGroup, &["beta-testers"]).await?;
    let mut draft = revisions::open_draft(&old).await?.expect("a draft");
    update!(draft {
        status: RevisionStatus::Discarded
    })
    .await?;
    let (_plain, rule) = flag_with_rule("plain-in", &staging).await?;
    use_group(&rule, Operator::In, &["beta-testers"]).await?;
    let (_other, rule) = flag_with_rule("other-group", &staging).await?;
    use_group(&rule, Operator::InGroup, &["old-testers"]).await?;

    app.get("/saved-groups/beta-testers/edit")
        .acting_as(&editor)
        .await
        .assert_inertia()
        .equals(
            "uses",
            json!([
                { "flag": "checkout-redesign", "environment": "production", "live": true, "draft": true },
                { "flag": "new-pricing", "environment": "staging", "live": false, "draft": true },
                { "flag": "new-pricing", "environment": "production", "live": true, "draft": false },
            ]),
        );
    assert_eq!(
        FlagRevision::query()
            .filter(FlagRevision::status.eq(RevisionStatus::Draft))
            .count()
            .await?,
        2
    );

    Ok(())
}

#[laravel::test]
async fn a_used_group_cant_be_deleted_until_its_rules_go(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let group = create!(SavedGroup::factory().conditions() { key: "internal-staff" }).await?;
    let production = create!(Environment::factory() { key: "production" }).await?;
    let (_checkout, rule) = flag_with_rule("checkout-redesign", &production).await?;
    use_group(&rule, Operator::MatchesGroup, &["internal-staff"]).await?;

    app.delete("/saved-groups/internal-staff")
        .acting_as(&editor)
        .await
        .assert_invalid_messages(&[(
            "saved_group",
            "Remove the rules that use it first: checkout-redesign in production, live.",
        )]);
    assert!(SavedGroup::find(group.id).await?.is_some());

    use_group(&rule, Operator::Equals, &["BR"]).await?;
    app.delete("/saved-groups/internal-staff")
        .acting_as(&editor)
        .await
        .assert_redirect_to("/saved-groups");
    assert!(SavedGroup::find(group.id).await?.is_none());

    let event = last_event().await?;
    assert_eq!(event.action, "saved_group.deleted");
    assert_eq!(event.subject_label, "internal-staff");
    assert_eq!(event.details, json!({}));

    Ok(())
}

#[laravel::test]
async fn an_id_groups_attribute_must_be_an_identifier(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    create!(Attribute::factory().string().identifier() { key: "id" }).await?;
    create!(Attribute::factory().string() { key: "country" }).await?;
    let ids_on =
        |attribute: &str| json!({ "key": "beta", "name": "Beta", "kind": "ids", "attribute": attribute, "ids": "u_1" });

    for (attribute, message) in [
        ("country", "Choose an identifier attribute."),
        ("user_id", "user_id isn't in the attribute schema."),
    ] {
        app.post("/saved-groups")
            .acting_as(&admin)
            .json(ids_on(attribute))
            .await
            .assert_invalid_messages(&[("attribute", message)]);
    }
    app.post("/saved-groups")
        .acting_as(&admin)
        .json(json!({
            "key": "staff",
            "name": "Staff",
            "kind": "conditions",
            "attribute": "country",
            "conditions": [{ "attribute": "country", "operator": "equals", "values": ["BR"] }],
        }))
        .await
        .assert_redirect_to("/saved-groups");
    app.post("/saved-groups")
        .acting_as(&admin)
        .json(ids_on("id"))
        .await
        .assert_redirect_to("/saved-groups");

    app.put("/saved-groups/beta")
        .acting_as(&admin)
        .json(json!({ "name": "Beta", "attribute": "country", "ids": "u_1" }))
        .await
        .assert_invalid_messages(&[("attribute", "Choose an identifier attribute.")]);
    assert_eq!(find("beta").await?.attribute, "id");

    Ok(())
}

#[laravel::test]
async fn a_condition_groups_conditions_follow_the_schema(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    create!(Attribute::factory().string() { key: "country" }).await?;
    create!(Attribute::factory().number() { key: "age" }).await?;
    create!(Attribute::factory().enumeration(&["free", "pro"]) { key: "plan" }).await?;
    let group = |condition: serde_json::Value| json!({ "key": "staff", "name": "Staff", "kind": "conditions", "conditions": [condition] });

    for (condition, field, message) in [
        (
            json!({ "attribute": "browser", "operator": "equals", "values": ["x"] }),
            "conditions.0.attribute",
            "browser isn't in the attribute schema.",
        ),
        (
            json!({ "attribute": "age", "operator": "contains", "values": ["1"] }),
            "conditions.0.operator",
            "Choose an operator that fits a number.",
        ),
        (
            json!({ "attribute": "plan", "operator": "equals", "values": ["gold"] }),
            "conditions.0.values",
            "gold isn't one of plan's values.",
        ),
    ] {
        app.post("/saved-groups")
            .acting_as(&admin)
            .json(group(condition))
            .await
            .assert_invalid_messages(&[(field, message)]);
    }
    app.assert_database_count("saved_groups", 0).await;

    app.post("/saved-groups")
        .acting_as(&admin)
        .json(group(
            json!({ "attribute": "plan", "operator": "in", "values": ["free", "pro"] }),
        ))
        .await
        .assert_redirect_to("/saved-groups");
    app.put("/saved-groups/staff")
        .acting_as(&admin)
        .json(json!({
            "name": "Staff",
            "conditions": [{ "attribute": "age", "operator": "greater_than", "values": ["old"] }],
        }))
        .await
        .assert_invalid_messages(&[("conditions.0.values", "Enter a number.")]);

    Ok(())
}

#[laravel::test]
async fn the_group_forms_send_the_schema(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    beta_testers().await?;
    create!(Attribute::factory().string().identifier() { key: "id" }).await?;
    create!(Attribute::factory().number() { key: "age" }).await?;
    create!(Attribute::factory().archived() { key: "plan_tier" }).await?;

    for url in ["/saved-groups/create", "/saved-groups/beta-testers/edit"] {
        app.get(url)
            .acting_as(&admin)
            .await
            .assert_inertia()
            .has_count("attributes", 2)
            .equals("attributes.0.key", "age")
            .equals("attributes.1.key", "id")
            .equals("attributes.1.identifier", true);
    }

    Ok(())
}
