use app::evaluation::Payload;
use app::models::{
    ApiKey, Environment, Flag, FlagEnvironment, FlagRevision, RevisionStatus, SdkConnection, TargetingRule, User,
};
use laravel::db::Json;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

async fn revisions_of(flag: &Flag) -> laravel::Result<Vec<FlagRevision>> {
    flag.revisions().order_by(FlagRevision::number.asc()).get().await
}

#[laravel::test]
async fn a_flag_saved_from_the_form_gets_a_published_revision_one(app: Application) -> laravel::Result<()> {
    let user = User::factory().editor().create().await?;

    app.post("/flags")
        .acting_as(&user)
        .form([
            ("key", "checkout-redesign"),
            ("value_type", "boolean"),
            ("default_value", "true"),
        ])
        .await
        .assert_redirect_to("/flags/checkout-redesign");

    let flag = Flag::query()
        .filter(Flag::key.eq("checkout-redesign"))
        .first_or_fail()
        .await?;
    let revisions = revisions_of(&flag).await?;
    assert_eq!(revisions.len(), 1);
    let first = &revisions[0];
    assert_eq!(first.number, 1);
    assert_eq!(first.status, RevisionStatus::Published);
    assert_eq!(first.default_value, json!(true));
    assert_eq!(first.created_by, Some(user.id));
    assert_eq!(first.published_by, Some(user.id));
    assert!(first.published_at.is_some());
    assert_eq!(flag.published_revision_id, Some(first.id));

    Ok(())
}

#[laravel::test]
async fn a_factory_flag_has_its_published_revision_one(_app: Application) -> laravel::Result<()> {
    let flag = Flag::factory().number().create().await?;

    let flag = Flag::find_or_fail(flag.id).await?;
    let revisions = revisions_of(&flag).await?;
    assert_eq!(revisions.len(), 1);
    assert_eq!(revisions[0].number, 1);
    assert_eq!(revisions[0].status, RevisionStatus::Published);
    assert_eq!(revisions[0].default_value, flag.default_value);
    assert_eq!(revisions[0].created_by, None);
    assert_eq!(flag.published_revision_id, Some(revisions[0].id));

    Ok(())
}

#[laravel::test]
async fn rows_and_rules_made_without_a_revision_join_the_live_one(_app: Application) -> laravel::Result<()> {
    let flag = Flag::factory().create().await?;
    let environment = Environment::factory().create().await?;

    let row = create!(FlagEnvironment {
        flag: &flag,
        environment: &environment
    })
    .await?;
    let rule = create!(TargetingRule::factory() { flag_environment: &row }).await?;
    let made = FlagEnvironment::factory().create().await?;

    let live = Flag::find_or_fail(flag.id).await?.live_revision_id()?;
    assert_eq!(row.flag_revision_id, live);
    assert_eq!(rule.flag_environment_id, row.id);
    let made_flag = Flag::find_or_fail(made.flag_id).await?;
    assert_eq!(made.flag_revision_id, made_flag.live_revision_id()?);

    Ok(())
}

#[laravel::test]
async fn revision_numbers_are_unique_per_flag(_app: Application) -> laravel::Result<()> {
    let flag = Flag::factory().create().await?;
    let other = Flag::factory().create().await?;

    let duplicate = create!(FlagRevision {
        flag: &flag,
        number: 1,
        status: RevisionStatus::Discarded,
        default_value: json!(false),
    })
    .await;
    assert!(duplicate.is_err());

    create!(FlagRevision {
        flag: &other,
        number: 2,
        status: RevisionStatus::Published,
        default_value: json!(false),
    })
    .await?;

    Ok(())
}

#[laravel::test]
async fn a_flag_holds_at_most_one_draft(_app: Application) -> laravel::Result<()> {
    let flag = Flag::factory().create().await?;
    let other = Flag::factory().create().await?;
    let draft = |flag: &Flag, number: i32| {
        create!(FlagRevision {
            flag,
            number,
            status: RevisionStatus::Draft,
            default_value: json!(false),
        })
    };

    draft(&flag, 2).await?;
    assert!(draft(&flag, 3).await.is_err());
    draft(&other, 2).await?;

    create!(FlagRevision {
        flag: &flag,
        number: 3,
        status: RevisionStatus::Discarded,
        default_value: json!(false),
    })
    .await?;

    Ok(())
}

#[laravel::test]
async fn a_new_rule_is_its_own_origin_and_a_copy_keeps_its_origin(_app: Application) -> laravel::Result<()> {
    let row = FlagEnvironment::factory().create().await?;

    let first = create!(TargetingRule::factory() { flag_environment: &row }).await?;
    let second = create!(TargetingRule::factory() { flag_environment: &row, position: 2 }).await?;
    let copy = create!(TargetingRule {
        flag_environment: &row,
        origin_id: first.id,
        position: 3,
        conditions: Json(vec![]),
        value: json!(true),
    })
    .await?;

    assert_eq!(first.origin_id, first.id);
    assert_eq!(second.origin_id, second.id);
    assert_eq!(copy.origin_id, first.id);
    let saved = TargetingRule::find_or_fail(second.id).await?;
    assert_eq!(saved.origin_id, second.id);

    Ok(())
}

#[laravel::test]
async fn deleting_a_flag_deletes_its_revisions_rows_and_rules(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let flag = create!(Flag::factory() { key: "checkout-redesign" }).await?;
    let kept = Flag::factory().create().await?;
    let row = create!(FlagEnvironment::factory() { flag: &flag }).await?;
    create!(TargetingRule::factory() { flag_environment: &row }).await?;
    create!(FlagRevision {
        flag: &flag,
        number: 2,
        status: RevisionStatus::Draft,
        default_value: json!(true),
    })
    .await?;
    create!(FlagEnvironment::factory() { flag: &kept }).await?;

    app.delete("/flags/checkout-redesign")
        .acting_as(&user)
        .await
        .assert_redirect_to("/flags");

    app.assert_database_count("flag_revisions", 1).await;
    app.assert_database_count("flag_environments", 1).await;
    app.assert_database_count("targeting_rules", 0).await;

    Ok(())
}

async fn environment(key: &str) -> laravel::Result<Environment> {
    Environment::query()
        .filter(Environment::key.eq(key))
        .first_or_fail()
        .await
}

async fn payload(app: &Application, environment: &Environment) -> laravel::Result<Payload> {
    let connection = create!(SdkConnection::factory() { environment }).await?;

    Ok(serde_json::from_str(
        &app.get(format!("/api/sdk/{}", connection.client_key)).await.text(),
    )?)
}

async fn api_evaluation(app: &Application, environment: &Environment, attributes: Value) -> Value {
    let (_, secret) = ApiKey::issue(environment, None, "Checkout service")
        .await
        .expect("a key is issued");

    app.post("/api/evaluations")
        .token(&secret)
        .json(json!({ "attributes": attributes }))
        .await
        .assert_ok()
        .json()["features"]["checkout-redesign"]
        .clone()
}

fn rule_ids(payload: &Payload) -> Vec<u64> {
    payload.features["checkout-redesign"]
        .rules
        .iter()
        .map(|rule| rule.id)
        .collect()
}

/// `checkout-redesign`, default `false`, live in `production` with a `country is BR` rule. Its
/// draft revision 2 serves `true` by default and turns the flag on in `production` and `staging`,
/// each with a rule for everyone.
async fn checkout_with_a_draft() -> laravel::Result<TargetingRule> {
    let flag = create!(Flag::factory() { key: "checkout-redesign" }).await?;
    let production = create!(Environment::factory() { key: "production" }).await?;
    let staging = create!(Environment::factory() { key: "staging" }).await?;
    let live = create!(FlagEnvironment::factory() { flag: &flag, environment: &production }).await?;
    let brazil = create!(TargetingRule::factory() { flag_environment: &live }).await?;

    let draft = create!(FlagRevision {
        flag: &flag,
        number: 2,
        status: RevisionStatus::Draft,
        default_value: json!(true),
    })
    .await?;
    for environment in [&production, &staging] {
        let row = create!(FlagEnvironment {
            flag: &flag,
            flag_revision: &draft,
            environment,
            enabled: true,
        })
        .await?;
        create!(TargetingRule {
            flag_environment: &row,
            position: 1,
            conditions: Json(vec![]),
            value: json!(true),
        })
        .await?;
    }

    Ok(brazil)
}

#[laravel::test]
async fn a_draft_changes_no_payload_or_api_answer(app: Application) -> laravel::Result<()> {
    let brazil = checkout_with_a_draft().await?;
    let (production, staging) = (environment("production").await?, environment("staging").await?);

    let in_production = payload(&app, &production).await?;
    assert_eq!(rule_ids(&in_production), [brazil.id]);
    assert_eq!(in_production.features["checkout-redesign"].default_value, json!(false));
    assert!(!payload(&app, &staging).await?.features["checkout-redesign"].enabled);

    let us = json!({ "country": "US" });
    assert_eq!(
        api_evaluation(&app, &production, us.clone()).await,
        json!({ "value": false, "reason": "default" })
    );
    assert_eq!(
        api_evaluation(&app, &staging, us).await,
        json!({ "value": null, "reason": "off" })
    );

    Ok(())
}

#[laravel::test]
async fn a_draft_changes_nothing_in_the_admin(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let brazil = checkout_with_a_draft().await?;
    let (production, staging) = (environment("production").await?, environment("staging").await?);

    app.get("/flags/checkout-redesign")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("live.number", 1)
        .has_count("live.flag_environments", 1)
        .equals("live.flag_environments.0.environment_id", production.id)
        .has_count("live.flag_environments.0.targeting_rules", 1)
        .equals("live.flag_environments.0.targeting_rules.0.id", brazil.id)
        .equals("flag.default_value", false);

    app.get("/flags")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("flags.data.0.published_revision.flag_environments", 1)
        .equals(
            "flags.data.0.published_revision.flag_environments.0.environment_id",
            production.id,
        );

    app.post("/flags/checkout-redesign/evaluations")
        .acting_as(&user)
        .json(json!({ "attributes": r#"{"country": "US"}"# }))
        .follow_redirects()
        .await
        .assert_inertia()
        .flash(
            "evaluations",
            json!([
                { "environment_id": production.id, "value": false, "reason": "default" },
                { "environment_id": staging.id, "value": null, "reason": "off" },
            ]),
        );

    Ok(())
}

#[laravel::test]
async fn rules_go_out_under_their_origin_ids(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let mut flag = create!(Flag::factory() { key: "checkout-redesign" }).await?;
    let production = create!(Environment::factory() { key: "production" }).await?;
    let first = create!(FlagEnvironment::factory() { flag: &flag, environment: &production }).await?;
    let brazil = create!(TargetingRule::factory() { flag_environment: &first }).await?;

    let second = create!(FlagRevision {
        flag: &flag,
        number: 2,
        status: RevisionStatus::Published,
        default_value: json!(false),
        published_at: laravel::now().timestamp(),
    })
    .await?;
    let row = create!(FlagEnvironment {
        flag: &flag,
        flag_revision: &second,
        environment: &production,
        enabled: true,
    })
    .await?;
    let copy = create!(TargetingRule {
        flag_environment: &row,
        origin_id: brazil.id,
        position: 1,
        conditions: brazil.conditions.clone(),
        value: json!(true),
    })
    .await?;
    update!(flag {
        published_revision: &second
    })
    .await?;
    assert_ne!(copy.id, brazil.id);

    assert_eq!(rule_ids(&payload(&app, &production).await?), [brazil.id]);
    assert_eq!(
        api_evaluation(&app, &production, json!({ "country": "BR" })).await,
        json!({ "value": true, "reason": "rule", "rule_id": brazil.id })
    );
    app.post("/flags/checkout-redesign/evaluations")
        .acting_as(&user)
        .json(json!({ "attributes": r#"{"country": "BR"}"# }))
        .follow_redirects()
        .await
        .assert_inertia()
        .equals("live.number", 2)
        .equals("live.flag_environments.0.targeting_rules.0.id", copy.id)
        .equals("live.flag_environments.0.targeting_rules.0.origin_id", brazil.id)
        .flash(
            "evaluations",
            json!([{ "environment_id": production.id, "value": true, "reason": "rule", "rule_id": brazil.id }]),
        );

    Ok(())
}

#[laravel::test]
async fn editing_the_default_value_updates_the_live_revision_too(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let flag = create!(Flag::factory() { key: "checkout-redesign" }).await?;

    app.put("/flags/checkout-redesign")
        .acting_as(&user)
        .form([("description", ""), ("default_value", "true")])
        .await
        .assert_redirect_to("/flags/checkout-redesign");

    let flag = Flag::find_or_fail(flag.id).await?;
    let live = FlagRevision::find_or_fail(flag.live_revision_id()?).await?;
    assert_eq!(flag.default_value, json!(true));
    assert_eq!(live.default_value, json!(true));

    Ok(())
}
