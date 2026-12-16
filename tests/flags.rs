use app::actions::revisions;
use app::models::{Attribute, Flag, FlagEnvironment, Project, TargetingRule, User, ValueType};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_factory_makes_a_flag_of_each_type(_app: Application) -> laravel::Result<()> {
    let created = [
        Flag::factory().create().await?,
        Flag::factory().string().create().await?,
        Flag::factory().number().create().await?,
        Flag::factory().json().create().await?,
    ];

    let saved = Flag::query().order_by(Flag::id.asc()).get().await?;

    let types: Vec<_> = saved.iter().map(|flag| flag.value_type).collect();
    assert_eq!(
        types,
        [
            ValueType::Boolean,
            ValueType::String,
            ValueType::Number,
            ValueType::Json
        ]
    );

    for (saved, created) in saved.iter().zip(&created) {
        assert_eq!(saved.key, created.key);
        assert_eq!(saved.default_value, created.default_value);
    }

    assert!(saved[0].default_value.is_boolean());
    assert!(saved[1].default_value.is_string());
    assert!(saved[2].default_value.is_number());
    assert!(saved[3].default_value.is_object());

    Ok(())
}

#[laravel::test]
async fn keys_are_unique(_app: Application) -> laravel::Result<()> {
    create!(Flag::factory() { key: "checkout-redesign" }).await?;

    let duplicate = create!(Flag::factory() { key: "checkout-redesign" }).await;

    assert!(duplicate.is_err());

    Ok(())
}

#[test]
fn submitted_values_parse_by_type() {
    use ValueType::{Boolean, Json, Number, String};
    use serde_json::json;

    let accepted = [
        (Boolean, "true", json!(true)),
        (Boolean, "false", json!(false)),
        (String, "any text", json!("any text")),
        (String, "", json!("")),
        (Number, "3", json!(3)),
        (Number, "-1.5", json!(-1.5)),
        (Number, " 42 ", json!(42)),
        (Json, r#"{"enabled":true}"#, json!({ "enabled": true })),
        (Json, "[1, 2]", json!([1, 2])),
        (Json, "null", json!(null)),
    ];

    for (value_type, input, expected) in accepted {
        assert_eq!(value_type.parse(input), Some(expected), "{value_type:?} {input:?}");
    }

    let rejected = [
        (Boolean, "True"),
        (Boolean, "1"),
        (Boolean, ""),
        (Number, "abc"),
        (Number, "NaN"),
        (Number, "1e400"),
        (Number, ""),
        (Json, "{bad"),
        (Json, ""),
    ];

    for (value_type, input) in rejected {
        assert_eq!(value_type.parse(input), None, "{value_type:?} {input:?}");
    }
}

async fn admin() -> laravel::Result<User> {
    User::factory().create().await
}

#[laravel::test]
async fn a_guest_is_sent_from_flags_to_sign_in(app: Application) {
    app.get("/flags").await.assert_redirect_to("/login").assert_guest();
}

#[laravel::test]
async fn flags_are_listed_newest_update_first(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let now = laravel::now();

    for (key, hours_ago) in [
        ("updated-yesterday", 24),
        ("updated-now", 0),
        ("updated-an-hour-ago", 1),
    ] {
        create!(Flag::factory() {
            key,
            updated_at: now.minus(hours_ago.hours()),
        })
        .await?;
    }

    app.get("/flags")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Flags/Index")
        .has_count("flags.data", 3)
        .equals("flags.data.0.key", "updated-now")
        .equals("flags.data.1.key", "updated-an-hour-ago")
        .equals("flags.data.2.key", "updated-yesterday");

    Ok(())
}

#[laravel::test]
async fn flags_updated_together_list_newest_created_first(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let now = laravel::now();

    for key in ["first", "second"] {
        create!(Flag::factory() { key, updated_at: now.clone() }).await?;
    }

    app.get("/flags")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("flags.data.0.key", "second")
        .equals("flags.data.1.key", "first");

    Ok(())
}

#[laravel::test]
async fn the_list_pages_at_fifty(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    Flag::factory().count(51).create().await?;

    app.get("/flags")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("flags.data", 50)
        .equals("flags.total", 51)
        .equals("flags.last_page", 2);

    app.get("/flags?page=2")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("flags.data", 1)
        .equals("flags.current_page", 2);

    Ok(())
}

#[laravel::test]
async fn an_empty_list_has_no_flags(app: Application) -> laravel::Result<()> {
    let user = admin().await?;

    app.get("/flags")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Flags/Index")
        .has_count("flags.data", 0)
        .equals("flags.total", 0);

    Ok(())
}

#[laravel::test]
async fn the_list_counts_the_live_rules_per_environment(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let now = laravel::now();
    let checkout = create!(Flag::factory() { key: "checkout-redesign", updated_at: now.clone() }).await?;
    create!(Flag::factory() { key: "untouched", updated_at: now.minus(1.hours()) }).await?;
    let on = create!(FlagEnvironment::factory() { flag: &checkout }).await?;
    let off = create!(FlagEnvironment::factory() { flag: &checkout, enabled: false }).await?;
    for row in [&on, &on, &off] {
        create!(TargetingRule::factory() { flag_environment: row }).await?;
    }
    let draft = revisions::draft(&Flag::find_or_fail(checkout.id).await?, &user).await?;
    let drafted = draft.flag_environments().first_or_fail().await?;
    create!(TargetingRule::factory() { flag_environment: &drafted }).await?;

    app.get("/flags")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Flags/Index")
        .equals("flags.data.0.key", "checkout-redesign")
        .has_count("flags.data.0.published_revision.flag_environments", 2)
        .satisfies(
            "flags.data.0.published_revision.flag_environments",
            |rows: Vec<serde_json::Value>| {
                rows.iter()
                    .any(|row| row["enabled"] == true && row["targeting_rules_count"] == 2)
                    && rows
                        .iter()
                        .any(|row| row["enabled"] == false && row["targeting_rules_count"] == 1)
            },
        )
        // Present though empty: relationships are never lazy-loaded, so only `with` puts it here.
        .has_count("flags.data.1.published_revision.flag_environments", 0);

    Ok(())
}

#[laravel::test]
async fn a_guest_is_sent_from_a_flag_to_sign_in(app: Application) -> laravel::Result<()> {
    create!(Flag::factory() { key: "checkout-redesign" }).await?;

    app.get("/flags/checkout-redesign")
        .await
        .assert_redirect_to("/login")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn the_flag_page_renders(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    Flag::factory().json().create().key("pricing-config").await?;

    app.get("/flags/pricing-config")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Flags/Show")
        .equals("flag.key", "pricing-config")
        .equals("flag.value_type", "json")
        .equals("flag.default_value", serde_json::json!({ "enabled": true }));

    Ok(())
}

#[laravel::test]
async fn an_unknown_key_is_not_found(app: Application) -> laravel::Result<()> {
    let user = admin().await?;

    app.get("/flags/nope").acting_as(&user).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn flags_are_found_by_key_not_id(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let flag = Flag::factory().create().await?;

    app.get(format!("/flags/{}", flag.id))
        .acting_as(&user)
        .await
        .assert_not_found();

    Ok(())
}

async fn find(key: &str) -> laravel::Result<Flag> {
    Flag::query().filter(Flag::key.eq(key)).first_or_fail().await
}

#[laravel::test]
async fn a_guest_is_sent_from_the_create_form_to_sign_in(app: Application) {
    app.get("/flags/create")
        .await
        .assert_redirect_to("/login")
        .assert_guest();
}

#[laravel::test]
async fn the_create_form_renders(app: Application) -> laravel::Result<()> {
    let user = admin().await?;

    app.get("/flags/create")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Flags/Create");

    Ok(())
}

#[laravel::test]
async fn each_type_saves_its_typed_value(app: Application) -> laravel::Result<()> {
    let user = admin().await?;

    let cases = [
        ("new-checkout", "boolean", "true", serde_json::json!(true)),
        ("greeting", "string", "Hello!", serde_json::json!("Hello!")),
        ("max-upload-mb", "number", "25", serde_json::json!(25)),
        (
            "pricing",
            "json",
            r#"{"plans":["free"]}"#,
            serde_json::json!({ "plans": ["free"] }),
        ),
    ];

    for (key, value_type, input, expected) in cases {
        app.post("/flags")
            .acting_as(&user)
            .form([
                ("key", key),
                ("value_type", value_type),
                ("description", "A flag."),
                ("default_value", input),
            ])
            .await
            .assert_redirect_to(format!("/flags/{key}"));

        let flag = find(key).await?;
        assert_eq!(flag.default_value, expected, "{key}");
        assert_eq!(flag.description.as_deref(), Some("A flag."));
    }

    Ok(())
}

#[laravel::test]
async fn an_empty_description_and_string_save(app: Application) -> laravel::Result<()> {
    let user = admin().await?;

    app.post("/flags")
        .acting_as(&user)
        .form([
            ("key", "empty"),
            ("value_type", "string"),
            ("description", ""),
            ("default_value", ""),
        ])
        .await
        .assert_redirect_to("/flags/empty");

    let flag = find("empty").await?;
    assert_eq!(flag.description, None);
    assert_eq!(flag.default_value, serde_json::json!(""));

    Ok(())
}

#[laravel::test]
async fn bad_keys_are_rejected(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    create!(Flag::factory() { key: "taken" }).await?;

    let cases = [
        ("Checkout", "lowercase letters"),
        ("1-flag", "start with a letter"),
        ("has space", "lowercase letters"),
        ("create", "The key create is reserved."),
        ("taken", "already been taken"),
        ("", "required"),
    ];

    for (key, message) in cases {
        app.post("/flags")
            .acting_as(&user)
            .form([("key", key), ("value_type", "boolean"), ("default_value", "false")])
            .await
            .assert_invalid(&["key"])
            .assert_invalid_messages(&[("key", message)]);
    }

    let long = "a".repeat(65);
    app.post("/flags")
        .acting_as(&user)
        .form([
            ("key", long.as_str()),
            ("value_type", "boolean"),
            ("default_value", "false"),
        ])
        .await
        .assert_invalid(&["key"]);

    app.assert_database_count("flags", 1).await;

    Ok(())
}

#[laravel::test]
async fn a_default_value_must_match_its_type(app: Application) -> laravel::Result<()> {
    let user = admin().await?;

    let cases = [
        ("number", "abc", "The default value must be a number."),
        ("boolean", "yes", "The default value must be true or false."),
        ("json", "{bad", "The default value must be valid JSON."),
        ("number", "", "The default value must be a number."),
    ];

    for (value_type, input, message) in cases {
        app.post("/flags")
            .acting_as(&user)
            .form([
                ("key", "mismatch"),
                ("value_type", value_type),
                ("default_value", input),
            ])
            .await
            .assert_invalid(&["default_value"])
            .assert_invalid_messages(&[("default_value", message)]);
    }

    app.assert_database_count("flags", 0).await;

    Ok(())
}

#[laravel::test]
async fn an_unknown_type_is_rejected(app: Application) -> laravel::Result<()> {
    let user = admin().await?;

    app.post("/flags")
        .acting_as(&user)
        .form([
            ("key", "dated"),
            ("value_type", "date"),
            ("default_value", "2026-12-05"),
        ])
        .await
        .assert_invalid(&["value_type"]);

    app.assert_database_count("flags", 0).await;

    Ok(())
}

#[laravel::test]
async fn every_error_shows_at_once(app: Application) -> laravel::Result<()> {
    let user = admin().await?;

    app.post("/flags")
        .acting_as(&user)
        .form([("key", "create"), ("value_type", "json"), ("default_value", "{bad")])
        .await
        .assert_invalid(&["key", "default_value"]);

    Ok(())
}

#[laravel::test]
async fn a_guest_is_sent_from_the_edit_form_to_sign_in(app: Application) -> laravel::Result<()> {
    create!(Flag::factory() { key: "checkout-redesign" }).await?;

    app.get("/flags/checkout-redesign/edit")
        .await
        .assert_redirect_to("/login")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn the_edit_form_renders(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    create!(Flag::factory() { key: "checkout-redesign" }).await?;

    app.get("/flags/checkout-redesign/edit")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Flags/Edit")
        .equals("flag.key", "checkout-redesign");

    Ok(())
}

#[laravel::test]
async fn an_update_saves_the_description_and_default_value(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    Flag::factory().number().create().key("max-upload-mb").await?;

    app.put("/flags/max-upload-mb")
        .acting_as(&user)
        .form([("description", "The largest upload."), ("default_value", "50")])
        .await
        .assert_redirect_to("/flags/max-upload-mb");

    let flag = find("max-upload-mb").await?;
    assert_eq!(flag.description.as_deref(), Some("The largest upload."));
    // The default value is behavior, so it waits in the draft.
    assert_eq!(revisions::current(&flag).await?.default_value, serde_json::json!(50));

    Ok(())
}

#[laravel::test]
async fn an_empty_description_clears_it(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    create!(Flag::factory() { key: "checkout-redesign" }).await?;

    app.put("/flags/checkout-redesign")
        .acting_as(&user)
        .form([("description", ""), ("default_value", "true")])
        .await
        .assert_redirect_to("/flags/checkout-redesign");

    let flag = find("checkout-redesign").await?;
    assert_eq!(flag.description, None);
    assert_eq!(revisions::current(&flag).await?.default_value, serde_json::json!(true));

    Ok(())
}

#[laravel::test]
async fn the_stored_type_decides_the_default_value(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let flag = Flag::factory().number().create().key("max-upload-mb").await?;

    app.put("/flags/max-upload-mb")
        .acting_as(&user)
        .form([("value_type", "string"), ("default_value", "abc")])
        .await
        .assert_invalid(&["default_value"])
        .assert_invalid_messages(&[("default_value", "The default value must be a number.")]);

    assert_eq!(find("max-upload-mb").await?.default_value, flag.default_value);

    Ok(())
}

#[laravel::test]
async fn a_new_default_value_of_each_type_waits_in_the_draft(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let cases = [
        (Flag::factory(), "true", serde_json::json!(true)),
        (Flag::factory().string(), "dark", serde_json::json!("dark")),
        (Flag::factory().number(), "50", serde_json::json!(50)),
        (
            Flag::factory().json(),
            r#"{"plans": ["free"]}"#,
            serde_json::json!({ "plans": ["free"] }),
        ),
    ];

    for (factory, input, expected) in cases {
        let flag = factory.create().await?;

        app.put(format!("/flags/{}/default-value", flag.key))
            .acting_as(&user)
            .form([("default_value", input)])
            .await
            .assert_redirect_to(format!("/flags/{}", flag.key));

        assert_eq!(revisions::current(&flag).await?.default_value, expected);
        assert_eq!(find(&flag.key).await?.default_value, flag.default_value);
    }

    Ok(())
}

#[laravel::test]
async fn the_stored_type_decides_the_new_default_value(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let cases = [
        (Flag::factory(), "yes", "The default value must be true or false."),
        (Flag::factory().number(), "abc", "The default value must be a number."),
        (Flag::factory().json(), "{bad", "The default value must be valid JSON."),
    ];

    for (factory, input, message) in cases {
        let flag = factory.create().await?;

        app.put(format!("/flags/{}/default-value", flag.key))
            .acting_as(&user)
            .form([("value_type", "string"), ("default_value", input)])
            .await
            .assert_invalid(&["default_value"])
            .assert_invalid_messages(&[("default_value", message)]);

        assert!(revisions::open_draft(&flag).await?.is_none());
    }

    Ok(())
}

#[laravel::test]
async fn an_unchanged_default_value_opens_no_draft(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let flag = create!(Flag::factory() {
        key: "checkout-redesign",
        default_value: serde_json::json!(false),
    })
    .await?;

    app.put("/flags/checkout-redesign/default-value")
        .acting_as(&user)
        .form([("default_value", "false")])
        .await
        .assert_redirect_to("/flags/checkout-redesign");

    assert!(revisions::open_draft(&flag).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn key_and_type_cannot_change(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    create!(Flag::factory() { key: "checkout-redesign" }).await?;

    app.put("/flags/checkout-redesign")
        .acting_as(&user)
        .form([
            ("key", "renamed"),
            ("value_type", "string"),
            ("description", "Still a boolean."),
            ("default_value", "true"),
        ])
        .await
        .assert_redirect_to("/flags/checkout-redesign");

    let flag = find("checkout-redesign").await?;
    assert_eq!(flag.value_type, ValueType::Boolean);
    assert_eq!(flag.description.as_deref(), Some("Still a boolean."));
    app.assert_database_missing("flags", serde_json::json!({ "key": "renamed" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn delete_removes_the_flag(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    create!(Flag::factory() { key: "checkout-redesign" }).await?;
    create!(Flag::factory() { key: "keep-me" }).await?;

    app.delete("/flags/checkout-redesign")
        .acting_as(&user)
        .await
        .assert_redirect_to("/flags");

    app.assert_database_missing("flags", serde_json::json!({ "key": "checkout-redesign" }))
        .await;
    app.assert_database_count("flags", 1).await;

    Ok(())
}

#[laravel::test]
async fn unknown_keys_are_not_found_on_edit_update_and_delete(app: Application) -> laravel::Result<()> {
    let user = admin().await?;

    app.get("/flags/nope/edit").acting_as(&user).await.assert_not_found();
    app.put("/flags/nope")
        .acting_as(&user)
        .form([("default_value", "true")])
        .await
        .assert_not_found();
    app.delete("/flags/nope").acting_as(&user).await.assert_not_found();

    Ok(())
}

async fn checkout_and_search() -> laravel::Result<(Project, Project)> {
    let search = create!(Project::factory() { key: "search", name: "Search" }).await?;
    let checkout = create!(Project::factory() { key: "checkout", name: "Checkout" }).await?;

    Ok((checkout, search))
}

#[laravel::test]
async fn the_forms_list_projects_by_name(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    checkout_and_search().await?;
    create!(Flag::factory() { key: "checkout-redesign" }).await?;

    for url in ["/flags/create", "/flags/checkout-redesign/edit"] {
        app.get(url)
            .acting_as(&user)
            .await
            .assert_inertia()
            .has_count("projects", 2)
            .equals("projects.0.key", "checkout")
            .equals("projects.1.key", "search");
    }

    Ok(())
}

#[laravel::test]
async fn a_flag_saves_with_a_project_or_with_none(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let (checkout, _) = checkout_and_search().await?;

    let id = checkout.id.to_string();
    app.post("/flags")
        .acting_as(&user)
        .form([
            ("key", "checkout-redesign"),
            ("value_type", "boolean"),
            ("default_value", "false"),
            ("project_id", id.as_str()),
        ])
        .await
        .assert_redirect_to("/flags/checkout-redesign");
    app.post("/flags")
        .acting_as(&user)
        .form([
            ("key", "max-upload-mb"),
            ("value_type", "number"),
            ("default_value", "10"),
            ("project_id", ""),
        ])
        .await
        .assert_redirect_to("/flags/max-upload-mb");

    assert_eq!(find("checkout-redesign").await?.project_id, Some(checkout.id));
    assert_eq!(find("max-upload-mb").await?.project_id, None);

    Ok(())
}

#[laravel::test]
async fn the_project_changes_on_edit_or_goes(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let (checkout, search) = checkout_and_search().await?;
    Flag::factory()
        .create()
        .key("checkout-redesign")
        .project_id(Some(checkout.id))
        .await?;

    let id = search.id.to_string();
    app.put("/flags/checkout-redesign")
        .acting_as(&user)
        .form([("default_value", "false"), ("project_id", id.as_str())])
        .await
        .assert_redirect_to("/flags/checkout-redesign");
    assert_eq!(find("checkout-redesign").await?.project_id, Some(search.id));

    app.put("/flags/checkout-redesign")
        .acting_as(&user)
        .form([("default_value", "false"), ("project_id", "")])
        .await
        .assert_redirect_to("/flags/checkout-redesign");
    assert_eq!(find("checkout-redesign").await?.project_id, None);

    Ok(())
}

#[laravel::test]
async fn an_unknown_project_is_a_field_error(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let (checkout, _) = checkout_and_search().await?;
    Flag::factory()
        .create()
        .key("checkout-redesign")
        .project_id(Some(checkout.id))
        .await?;

    app.post("/flags")
        .acting_as(&user)
        .form([
            ("key", "new-flag"),
            ("value_type", "boolean"),
            ("default_value", "false"),
            ("project_id", "999999"),
        ])
        .await
        .assert_invalid_messages(&[("project_id", "Choose a project from the list.")]);
    app.put("/flags/checkout-redesign")
        .acting_as(&user)
        .form([("default_value", "false"), ("project_id", "999999")])
        .await
        .assert_invalid_messages(&[("project_id", "Choose a project from the list.")]);

    app.assert_database_count("flags", 1).await;
    assert_eq!(find("checkout-redesign").await?.project_id, Some(checkout.id));

    Ok(())
}

#[laravel::test]
async fn the_flag_page_carries_its_project(app: Application) -> laravel::Result<()> {
    let user = User::factory().viewer().create().await?;
    let (checkout, _) = checkout_and_search().await?;
    Flag::factory()
        .create()
        .key("checkout-redesign")
        .project_id(Some(checkout.id))
        .await?;
    Flag::factory().create().key("max-upload-mb").await?;

    app.get("/flags/checkout-redesign")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("header.project.key", "checkout")
        .equals("header.project.name", "Checkout");
    app.get("/flags/max-upload-mb")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("header.project", serde_json::Value::Null);

    Ok(())
}

#[laravel::test]
async fn the_list_filters_by_project(app: Application) -> laravel::Result<()> {
    let user = User::factory().viewer().create().await?;
    let (checkout, search) = checkout_and_search().await?;
    Flag::factory()
        .create()
        .key("checkout-redesign")
        .project_id(Some(checkout.id))
        .await?;
    Flag::factory()
        .create()
        .key("one-click-pay")
        .project_id(Some(checkout.id))
        .await?;
    Flag::factory()
        .create()
        .key("fuzzy-search")
        .project_id(Some(search.id))
        .await?;
    Flag::factory().create().key("max-upload-mb").await?;

    app.get("/flags")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("flags.total", 4)
        .has_count("projects", 2)
        .equals("projects.0.key", "checkout")
        .equals("projects.1.key", "search");

    app.get("/flags?project=checkout")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("filter.project", "checkout")
        .equals("flags.total", 2)
        .each("flags.data", |flag| flag.equals("project_id", checkout.id).etc());

    app.get("/flags?project=none")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("filter.project", "none")
        .equals("flags.total", 1)
        .equals("flags.data.0.key", "max-upload-mb");

    Ok(())
}

#[laravel::test]
async fn an_unknown_project_lists_nothing(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    Flag::factory().create().await?;

    app.get("/flags?project=nope")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Flags/Index")
        .equals("filter.project", "nope")
        .equals("flags.total", 0);

    Ok(())
}

#[laravel::test]
async fn a_filtered_list_keeps_its_filter_on_page_two(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let (checkout, _) = checkout_and_search().await?;
    let id = checkout.id;
    Flag::factory()
        .count(51)
        .state(move |flag, _| flag.project_id(Some(id)))
        .create()
        .await?;
    Flag::factory().create().await?;

    app.get("/flags?project=checkout")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("flags.total", 51)
        .satisfies("flags.links", |links: Vec<serde_json::Value>| {
            links.iter().any(|link| {
                link["url"]
                    .as_str()
                    .is_some_and(|url| url.contains("project=checkout") && url.contains("page=2"))
            })
        });

    app.get("/flags?project=checkout&page=2")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("flags.data", 1);

    Ok(())
}

#[laravel::test]
async fn the_search_matches_any_part_of_the_key(app: Application) -> laravel::Result<()> {
    let user = User::factory().viewer().create().await?;
    for key in [
        "checkout-redesign",
        "express-checkout",
        "max_upload-mb",
        "maxi-upload-mb",
    ] {
        create!(Flag::factory() { key }).await?;
    }

    for (search, found) in [
        ("checkout", 2),
        ("CHECKOUT", 2),
        ("redes", 1),
        ("max_", 1),
        ("%", 0),
        ("", 4),
    ] {
        app.get(format!("/flags?search={}", search.replace('%', "%25")))
            .acting_as(&user)
            .await
            .assert_inertia()
            .equals("flags.total", found)
            .equals("counts.all", found)
            .equals("counts.drafts", 0);
    }

    Ok(())
}

#[laravel::test]
async fn the_drafts_tab_lists_flags_until_their_draft_closes(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let published = create!(Flag::factory() { key: "published" }).await?;
    let discarded = create!(Flag::factory() { key: "discarded" }).await?;
    create!(Flag::factory() { key: "untouched" }).await?;
    let drafts = async || {
        let page = app.get("/flags?status=draft").acting_as(&user).await.assert_inertia();
        page.equals("filter.status", "draft").equals("counts.all", 3);
        let flags = page.prop("flags.data").and_then(|flags| flags.as_array()).cloned();

        flags
            .unwrap_or_default()
            .iter()
            .filter_map(|flag| flag["key"].as_str().map(str::to_owned))
            .collect::<Vec<_>>()
    };
    assert!(drafts().await.is_empty());

    for flag in [&published, &discarded] {
        revisions::draft(&Flag::find_or_fail(flag.id).await?, &user).await?;
    }
    assert_eq!(drafts().await.len(), 2);

    let flag = Flag::find_or_fail(published.id).await?;
    let draft = revisions::draft(&flag, &user).await?;
    revisions::publish(&flag, &draft, &user, None).await?;
    assert_eq!(drafts().await, ["discarded"]);

    app.delete("/flags/discarded/revisions/2").acting_as(&user).await;
    assert!(drafts().await.is_empty());

    Ok(())
}

#[laravel::test]
async fn the_filters_combine_and_page_two_keeps_them(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let (checkout, _) = checkout_and_search().await?;
    for number in 0..51 {
        let flag = create!(Flag::factory() { key: format!("checkout-{number}") }).await?;
        revisions::draft(&Flag::find_or_fail(flag.id).await?, &user).await?;
    }
    // Each of these misses one of the three.
    let elsewhere = create!(Flag::factory() { key: "checkout-in-project", project_id: Some(checkout.id) }).await?;
    let unmatched = create!(Flag::factory() { key: "max-upload-mb" }).await?;
    for flag in [&elsewhere, &unmatched] {
        revisions::draft(&Flag::find_or_fail(flag.id).await?, &user).await?;
    }
    create!(Flag::factory() { key: "checkout-without-draft" }).await?;

    app.get("/flags?project=none&search=checkout&status=draft")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("flags.total", 51)
        .equals("counts.all", 52)
        .equals("counts.drafts", 51)
        .satisfies("flags.next_page_url", |url: String| {
            ["project=none", "search=checkout", "status=draft", "page=2"]
                .iter()
                .all(|part| url.contains(part))
        });

    app.get("/flags?status=published")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("filter.status", ())
        .equals("flags.total", 54);

    Ok(())
}

#[laravel::test]
async fn the_flag_page_sends_the_schema(app: Application) -> laravel::Result<()> {
    let viewer = User::factory().viewer().create().await?;
    create!(Flag::factory() { key: "checkout-redesign" }).await?;
    create!(Attribute::factory().string().identifier() { key: "id" }).await?;
    create!(Attribute::factory().enumeration(&["free", "pro"]) { key: "plan" }).await?;
    create!(Attribute::factory().archived() { key: "plan_tier" }).await?;

    app.get("/flags/checkout-redesign")
        .acting_as(&viewer)
        .await
        .assert_inertia()
        .has_count("attributes", 2)
        .equals("attributes.0.key", "id")
        .equals("attributes.1.key", "plan")
        .equals("attributes.1.data_type", "enum");

    Ok(())
}
