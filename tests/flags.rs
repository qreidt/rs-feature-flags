use app::models::{Flag, User, ValueType};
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
