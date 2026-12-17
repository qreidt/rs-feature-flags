use app::actions::revisions;
use app::models::{Condition, Environment, Flag, FlagEnvironment, Operator, SavedGroup, TargetingRule, User};
use app::seeders;
use laravel::db::Json;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const EVALUATIONS: &str = "/flags/checkout-redesign/evaluations";
const TEST_TAB: &str = "/flags/checkout-redesign/evaluations/create";
const NOT_AN_OBJECT: &str = r#"Enter a JSON object, such as {"country": "BR"}."#;

async fn admin() -> laravel::Result<User> {
    User::factory().create().await
}

fn attributes(value: Value) -> Value {
    json!({ "attributes": value.to_string() })
}

async fn environment(key: &str) -> laravel::Result<Environment> {
    Environment::query()
        .filter(Environment::key.eq(key))
        .first_or_fail()
        .await
}

/// `checkout-redesign`, default `false`, in three environments: on with a `country is BR` rule in
/// `development`, on with a `plan is pro` rule in `staging`, and no row in `production`.
async fn checkout_in_three_environments() -> laravel::Result<TargetingRule> {
    let flag = create!(Flag::factory() { key: "checkout-redesign", default_value: json!(false) }).await?;
    let development = create!(Environment::factory() { key: "development" }).await?;
    let staging = create!(Environment::factory() { key: "staging" }).await?;
    create!(Environment::factory() { key: "production" }).await?;

    let in_development = create!(FlagEnvironment::factory() { flag: &flag, environment: &development }).await?;
    let in_staging = create!(FlagEnvironment::factory() { flag: &flag, environment: &staging }).await?;

    let brazil = create!(TargetingRule::factory() { flag_environment: &in_development }).await?;
    let pro = Json(vec![Condition::new("plan", Operator::Equals, &["pro"])]);
    create!(TargetingRule::factory() { flag_environment: &in_staging, conditions: pro }).await?;

    Ok(brazil)
}

#[laravel::test]
async fn each_environment_gets_a_result(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let brazil = checkout_in_three_environments().await?;
    let (development, staging, production) = (
        environment("development").await?,
        environment("staging").await?,
        environment("production").await?,
    );

    app.post(EVALUATIONS)
        .acting_as(&user)
        .json(attributes(json!({ "country": "BR" })))
        .follow_redirects()
        .await
        .assert_ok()
        .assert_inertia()
        .component("Flags/Evaluations/Create")
        .flash(
            "evaluations",
            json!([
                { "environment_id": development.id, "value": true, "reason": "rule", "rule_id": brazil.id },
                { "environment_id": staging.id, "value": false, "reason": "default" },
                { "environment_id": production.id, "value": null, "reason": "off" },
            ]),
        );

    Ok(())
}

#[laravel::test]
async fn an_off_environment_is_off_even_when_a_rule_matches(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    checkout_in_three_environments().await?;
    let mut row = FlagEnvironment::query()
        .filter(FlagEnvironment::environment_id.eq(environment("development").await?.id))
        .first_or_fail()
        .await?;
    update!(row { enabled: false }).await?;

    app.post(EVALUATIONS)
        .acting_as(&user)
        .json(attributes(json!({ "country": "BR" })))
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("evaluations.0.reason", "off")
        .flash("evaluations.0.value", Value::Null);

    Ok(())
}

#[laravel::test]
async fn the_seeded_rule_serves_brazil_and_not_the_us(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;
    let user = admin().await?;
    let development = environment("development").await?;

    for (country, value, reason) in [("BR", true, "rule"), ("US", false, "default")] {
        app.post(EVALUATIONS)
            .acting_as(&user)
            .json(attributes(json!({ "country": country })))
            .follow_redirects()
            .await
            .assert_inertia()
            .flash("evaluations.0.environment_id", development.id)
            .flash("evaluations.0.value", value)
            .flash("evaluations.0.reason", reason);
    }

    Ok(())
}

#[laravel::test]
async fn a_rollout_rule_serves_only_the_users_in_its_share(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let mut brazil = checkout_in_three_environments().await?;
    update!(brazil {
        rollout_percentage: Some(25)
    })
    .await?;

    // Buckets 102 and 2822, around the 25% cut at 2500.
    for (id, value, reason) in [("u_8121", true, "rule"), ("u_2077", false, "default")] {
        app.post(EVALUATIONS)
            .acting_as(&user)
            .json(attributes(json!({ "country": "BR", "id": id })))
            .follow_redirects()
            .await
            .assert_inertia()
            .flash("evaluations.0.value", value)
            .flash("evaluations.0.reason", reason);
    }

    Ok(())
}

#[laravel::test]
async fn a_rule_buckets_users_by_its_own_hash_attribute(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let mut brazil = checkout_in_three_environments().await?;
    update!(brazil {
        rollout_percentage: Some(10),
        hash_attribute: "company_id"
    })
    .await?;

    // Buckets 2822 and 102: only the company's decides, against the 10% cut at 1000.
    for (id, company_id, value, reason) in [
        ("u_2077", "u_8121", true, "rule"),
        ("u_8121", "u_2077", false, "default"),
    ] {
        app.post(EVALUATIONS)
            .acting_as(&user)
            .json(attributes(
                json!({ "country": "BR", "id": id, "company_id": company_id }),
            ))
            .follow_redirects()
            .await
            .assert_inertia()
            .flash("evaluations.0.value", value)
            .flash("evaluations.0.reason", reason);
    }

    Ok(())
}

#[laravel::test]
async fn text_that_isnt_a_json_object_is_rejected(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    checkout_in_three_environments().await?;
    let too_long = format!(r#"{{"note": "{}"}}"#, "x".repeat(10_000));

    let cases = [
        ("", "The attributes field is required."),
        ("nope", NOT_AN_OBJECT),
        ("[1]", NOT_AN_OBJECT),
        (r#""BR""#, NOT_AN_OBJECT),
        ("{", NOT_AN_OBJECT),
    ];
    for (text, message) in cases {
        app.post(EVALUATIONS)
            .acting_as(&user)
            .json(json!({ "attributes": text }))
            .await
            .assert_invalid(&["attributes"])
            .assert_invalid_messages(&[("attributes", message)]);
    }

    app.post(EVALUATIONS)
        .acting_as(&user)
        .json(json!({ "attributes": too_long }))
        .await
        .assert_invalid(&["attributes"]);

    Ok(())
}

#[laravel::test]
async fn evaluating_writes_nothing(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    checkout_in_three_environments().await?;
    let rows = async || -> laravel::Result<Vec<(u64, bool)>> {
        let rows = FlagEnvironment::query()
            .order_by(FlagEnvironment::id.asc())
            .get()
            .await?;
        Ok(rows.into_iter().map(|row| (row.id, row.enabled)).collect())
    };
    let rows_before = rows().await?;

    app.post(EVALUATIONS)
        .acting_as(&user)
        .json(attributes(json!({ "country": "BR", "plan": "pro" })))
        .await
        .assert_redirect_to(TEST_TAB);

    assert_eq!(rows().await?, rows_before, "no row is added or changed");
    app.assert_database_count("targeting_rules", 2).await;

    Ok(())
}

#[laravel::test]
async fn a_guest_is_sent_to_sign_in(app: Application) -> laravel::Result<()> {
    checkout_in_three_environments().await?;

    app.post(EVALUATIONS)
        .json(attributes(json!({ "country": "BR" })))
        .header("x-inertia", "true")
        .header("accept", "text/html, application/xhtml+xml")
        .await
        .assert_redirect_to("/login")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn an_unknown_flag_is_not_found(app: Application) -> laravel::Result<()> {
    let user = admin().await?;

    app.post("/flags/nope/evaluations")
        .acting_as(&user)
        .json(attributes(json!({ "country": "BR" })))
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn rejected_attributes_are_not_kept_as_old_input(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    checkout_in_three_environments().await?;

    // As Inertia's router sends it, so a failure redirects back with the input flashed.
    app.post(EVALUATIONS)
        .acting_as(&user)
        .from(TEST_TAB)
        .json(json!({ "attributes": r#"{"email": "ana@example.com""# }))
        .header("x-inertia", "true")
        .header("accept", "text/html, application/xhtml+xml")
        .await
        .assert_redirect_to(TEST_TAB)
        .assert_session_missing_input("attributes");

    Ok(())
}

#[laravel::test]
async fn a_group_rule_in_the_draft_evaluates_with_its_group(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let flag = create!(Flag::factory() { key: "checkout-redesign", default_value: json!(false) }).await?;
    let development = create!(Environment::factory() { key: "development" }).await?;
    create!(FlagEnvironment::factory() { flag: &flag, environment: &development }).await?;
    create!(SavedGroup::factory().conditions() { key: "internal-staff" }).await?;
    let draft = revisions::draft(&Flag::find_or_fail(flag.id).await?, &user).await?;
    let row = FlagEnvironment::query()
        .filter(FlagEnvironment::flag_revision_id.eq(draft.id))
        .first_or_fail()
        .await?;
    let conditions = Json(vec![Condition::new("", Operator::MatchesGroup, &["internal-staff"])]);
    let rule = create!(TargetingRule::factory() { flag_environment: &row, conditions, value: json!(true) }).await?;

    let served = |email: &str, revision: Option<i32>| {
        let attributes = json!({ "email": email }).to_string();
        app.post(EVALUATIONS)
            .acting_as(&user)
            .json(json!({ "attributes": attributes, "revision": revision }))
            .follow_redirects()
    };

    served("ana@example.com", Some(draft.number))
        .await
        .assert_inertia()
        .flash(
            "evaluations",
            json!([{ "environment_id": development.id, "value": true, "reason": "rule", "rule_id": rule.id }]),
        );
    served("ana@acme.com", Some(draft.number)).await.assert_inertia().flash(
        "evaluations",
        json!([{ "environment_id": development.id, "value": false, "reason": "default" }]),
    );
    served("ana@example.com", None).await.assert_inertia().flash(
        "evaluations",
        json!([{ "environment_id": development.id, "value": false, "reason": "default" }]),
    );

    Ok(())
}

#[laravel::test]
async fn typed_attributes_evaluate_like_text(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let mut adults = checkout_in_three_environments().await?;
    update!(adults {
        conditions: Json(vec![
            Condition::new("age", Operator::GreaterThanOrEqual, &["18"]),
            Condition::new("beta", Operator::Equals, &["true"]),
        ])
    })
    .await?;

    // As Test attributes' fields send them: a number and a boolean, not their text.
    for (age, value, reason) in [(30.5, true, "rule"), (12.0, false, "default")] {
        app.post(EVALUATIONS)
            .acting_as(&user)
            .json(attributes(json!({ "age": age, "beta": true })))
            .follow_redirects()
            .await
            .assert_inertia()
            .flash("evaluations.0.value", value)
            .flash("evaluations.0.reason", reason);
    }

    Ok(())
}

#[laravel::test]
async fn the_test_tab_shows_the_revision_it_evaluates(app: Application) -> laravel::Result<()> {
    let viewer = User::factory().viewer().create().await?;
    let user = admin().await?;
    checkout_in_three_environments().await?;
    let live_view = format!("{TEST_TAB}?view=live");
    let shown = async |url: &str| {
        let page = app.get(url).acting_as(&viewer).await.assert_ok().assert_inertia();

        page.component("Flags/Evaluations/Create")
            .has_count("environments", 3)
            .prop("revision.number")
            .cloned()
    };
    assert_eq!(shown(TEST_TAB).await, Some(json!(1)));

    let flag = Flag::query()
        .filter(Flag::key.eq("checkout-redesign"))
        .first_or_fail()
        .await?;
    revisions::draft(&flag, &user).await?;
    assert_eq!(shown(TEST_TAB).await, Some(json!(2)));
    assert_eq!(shown(&live_view).await, Some(json!(1)));

    // Back to the revision evaluated, or its results would sit under the other one.
    for (revision, tab) in [(2, TEST_TAB), (1, live_view.as_str())] {
        app.post(EVALUATIONS)
            .acting_as(&viewer)
            .json(json!({ "attributes": "{}", "revision": revision }))
            .await
            .assert_redirect_to(tab);
    }

    Ok(())
}
