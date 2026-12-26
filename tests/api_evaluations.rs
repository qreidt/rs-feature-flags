use std::iter;
use std::sync::atomic::Ordering;

use app::evaluation::{Payload, bucket, evaluate};
use app::http::middleware::EvaluationSlots;
use app::models::{
    ApiKey, Condition, Environment, Flag, FlagEnvironment, Operator, Project, ReaderUsage, SavedGroup, SdkConnection,
    TargetingRule, User,
};
use app::seeders;
use app::testing;
use laravel::db::Json;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde_json::{Map, Value, json};

const EVALUATIONS: &str = "/api/evaluations";

const WATCH: &str = "watch-sdk-payloads";

async fn environment(key: &str) -> laravel::Result<Environment> {
    Environment::query()
        .filter(Environment::key.eq(key))
        .first_or_fail()
        .await
}

/// A secret for the environment with this key.
async fn secret_for(key: &str) -> laravel::Result<String> {
    let (_, secret) = ApiKey::issue(&environment(key).await?, None, "Checkout service").await?;

    Ok(secret)
}

async fn seed(app: &Application) {
    app.seed(seeders::environments).await;
    app.seed(seeders::flags).await;
}

/// The seeded `checkout-redesign` rules in `development`, in position order.
async fn seeded_rules() -> laravel::Result<Vec<TargetingRule>> {
    TargetingRule::query()
        .order_by(TargetingRule::position.asc())
        .get()
        .await
}

/// A user id whose bucket for `checkout-redesign` is inside the seeded 50% rollout, or outside it.
fn user_id(inside: bool) -> String {
    (1..)
        .map(|n| format!("u_{n}"))
        .find(|id| (bucket("checkout-redesign", id) < 5_000) == inside)
        .expect("some id lands on each side")
}

#[laravel::test]
async fn the_seeded_flags_answer_as_the_ticket_shows(app: Application) -> laravel::Result<()> {
    seed(&app).await;
    let secret = secret_for("development").await?;
    let brazil = &seeded_rules().await?[0];

    let response = app
        .post(EVALUATIONS)
        .token(&secret)
        .json(json!({ "attributes": { "id": "u_123", "country": "BR" } }))
        .await;

    response.assert_ok().assert_exact_json(json!({
        "environment": "development",
        "features": {
            "checkout-redesign": { "value": true, "reason": "rule", "rule_id": brazil.id },
            "max-upload-mb": { "value": null, "reason": "off" },
            "pricing-config": { "value": null, "reason": "off" },
            "welcome-message": { "value": null, "reason": "off" },
        },
    }));

    let body = response.text();
    let positions: Vec<usize> = [
        "checkout-redesign",
        "max-upload-mb",
        "pricing-config",
        "welcome-message",
    ]
    .iter()
    .map(|key| body.find(&format!("\"{key}\"")).expect("every flag is in the body"))
    .collect();
    assert!(positions.is_sorted(), "flags aren't sorted by key: {body}");

    Ok(())
}

#[laravel::test]
async fn every_environment_answers_as_the_flag_page_does(app: Application) -> laravel::Result<()> {
    seed(&app).await;
    let admin = User::factory().create().await?;
    let environments = ["development", "staging", "production"];
    let users = [
        json!({ "id": "u_123", "country": "BR" }),
        json!({ "id": user_id(true), "country": "US" }),
        json!({ "id": user_id(false), "country": "US" }),
        json!({}),
    ];

    for attributes in users {
        let page = app
            .post("/flags/checkout-redesign/evaluations")
            .acting_as(&admin)
            .json(json!({ "attributes": attributes.to_string() }))
            .follow_redirects()
            .await
            .assert_inertia();
        let tested = page.page().flash["evaluations"]
            .as_array()
            .expect("the flag page flashes one result per environment")
            .clone();

        for key in environments {
            let environment_id = environment(key).await?.id;
            let mut expected = tested
                .iter()
                .find(|result| result["environment_id"] == environment_id)
                .expect("the flag page tests every environment")
                .clone();
            expected
                .as_object_mut()
                .expect("a result is an object")
                .remove("environment_id");

            app.post(EVALUATIONS)
                .token(secret_for(key).await?)
                .json(json!({ "attributes": attributes }))
                .await
                .assert_ok()
                .assert_json_path("environment", key)
                .assert_json_path("features.checkout-redesign", expected);
        }
    }

    Ok(())
}

/// One environment with three flags: `on-with-rule` serves `"ruled"` to Brazil, `off` has no row,
/// and `on-without-match` has a rule for `plan` that this user doesn't have.
#[laravel::test]
async fn a_rule_an_off_flag_and_the_default(app: Application) -> laravel::Result<()> {
    let production = create!(Environment::factory() { key: "production" }).await?;
    let ruled = create!(Flag::factory() { key: "on-with-rule", default_value: json!("default") }).await?;
    create!(Flag::factory() { key: "off", default_value: json!(1) }).await?;
    let unmatched = create!(Flag::factory() { key: "on-without-match", default_value: json!(false) }).await?;

    let row = create!(FlagEnvironment::factory() { flag: &ruled, environment: &production }).await?;
    let brazil = Json(vec![Condition::new("country", Operator::Equals, &["BR"])]);
    let rule = create!(TargetingRule::factory() {
        flag_environment: &row,
        conditions: brazil,
        value: json!("ruled"),
    })
    .await?;

    let row = create!(FlagEnvironment::factory() { flag: &unmatched, environment: &production }).await?;
    let pro = Json(vec![Condition::new("plan", Operator::Equals, &["pro"])]);
    create!(TargetingRule::factory() { flag_environment: &row, conditions: pro, value: json!(true) }).await?;

    app.post(EVALUATIONS)
        .token(secret_for("production").await?)
        .json(json!({ "attributes": { "country": "BR", "plan": "free" } }))
        .await
        .assert_ok()
        .assert_exact_json(json!({
            "environment": "production",
            "features": {
                "off": { "value": null, "reason": "off" },
                "on-with-rule": { "value": "ruled", "reason": "rule", "rule_id": rule.id },
                "on-without-match": { "value": false, "reason": "default" },
            },
        }));

    Ok(())
}

#[laravel::test]
async fn a_user_outside_a_rollout_gets_the_next_rule(app: Application) -> laravel::Result<()> {
    let production = create!(Environment::factory() { key: "production" }).await?;
    let flag = create!(Flag::factory() { key: "new-search", default_value: json!("old") }).await?;
    let row = create!(FlagEnvironment::factory() { flag: &flag, environment: &production }).await?;

    create!(TargetingRule::factory() {
        flag_environment: &row,
        position: 1,
        conditions: Json(vec![]),
        rollout_percentage: 0,
        value: json!("paused"),
    })
    .await?;
    let next = create!(TargetingRule::factory() {
        flag_environment: &row,
        position: 2,
        conditions: Json(vec![]),
        value: json!("everyone"),
    })
    .await?;

    app.post(EVALUATIONS)
        .token(secret_for("production").await?)
        .json(json!({ "attributes": { "id": "u_1" } }))
        .await
        .assert_ok()
        .assert_json_path(
            "features.new-search",
            json!({ "value": "everyone", "reason": "rule", "rule_id": next.id }),
        );

    Ok(())
}

#[laravel::test]
async fn a_staging_key_sees_only_staging(app: Application) -> laravel::Result<()> {
    let staging = create!(Environment::factory() { key: "staging" }).await?;
    let production = create!(Environment::factory() { key: "production" }).await?;
    let banner = create!(Flag::factory() { key: "banner", default_value: json!("none") }).await?;
    let beta = create!(Flag::factory() { key: "beta", default_value: json!(false) }).await?;

    for (environment, value) in [(&staging, "staging banner"), (&production, "production banner")] {
        let row = create!(FlagEnvironment::factory() { flag: &banner, environment }).await?;
        create!(TargetingRule::factory() {
            flag_environment: &row,
            conditions: Json(vec![]),
            value: json!(value),
        })
        .await?;
    }
    create!(FlagEnvironment::factory() { flag: &beta, environment: &production }).await?;

    app.post(EVALUATIONS)
        .token(secret_for("staging").await?)
        .json(json!({ "attributes": {} }))
        .await
        .assert_ok()
        .assert_json_path("environment", "staging")
        .assert_json_path("features.banner.value", "staging banner")
        .assert_json_path("features.beta", json!({ "value": null, "reason": "off" }));

    Ok(())
}

#[laravel::test]
async fn a_missing_wrong_or_deleted_key_is_a_json_401(app: Application) -> laravel::Result<()> {
    let production = create!(Environment::factory() { key: "production" }).await?;
    let (deleted, deleted_secret) = ApiKey::issue(&production, None, "Old service").await?;
    deleted.delete().await?;
    let (_, live_secret) = ApiKey::issue(&production, None, "Checkout service").await?;
    let body = json!({ "attributes": { "id": "u_1" } });

    let secrets = [
        None,
        Some("sk_0000000000000000000000000000000000000000".to_owned()),
        Some(deleted_secret),
    ];

    for secret in secrets {
        let with_accept = app.post(EVALUATIONS).json(&body);
        let without_accept = app
            .post(EVALUATIONS)
            .header("content-type", "application/json")
            .body(body.to_string());

        for request in [with_accept, without_accept] {
            let request = match &secret {
                Some(secret) => request.token(secret),
                None => request,
            };

            request
                .await
                .assert_unauthorized()
                .assert_header_contains("content-type", "application/json")
                .assert_json_path("message", "Unauthenticated.");
        }
    }

    app.post(format!("{EVALUATIONS}?api_key={live_secret}"))
        .json(&body)
        .await
        .assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn attributes_must_be_an_object(app: Application) -> laravel::Result<()> {
    create!(Environment::factory() { key: "production" }).await?;
    let secret = secret_for("production").await?;

    for attributes in [json!(["BR"]), json!("BR"), json!(42)] {
        let body = json!({ "attributes": attributes });

        app.post(EVALUATIONS)
            .token(&secret)
            .json(&body)
            .await
            .assert_unprocessable()
            .assert_json_path_where("errors.attributes", |messages: Vec<String>| !messages.is_empty());

        app.post(EVALUATIONS)
            .token(&secret)
            .header("content-type", "application/json")
            .body(body.to_string())
            .await
            .assert_unprocessable()
            .assert_header_contains("content-type", "application/json");
    }

    Ok(())
}

#[laravel::test]
async fn a_body_without_attributes_evaluates_with_none(app: Application) -> laravel::Result<()> {
    seed(&app).await;
    let secret = secret_for("development").await?;

    for body in [json!({}), json!({ "attributes": null })] {
        app.post(EVALUATIONS)
            .token(&secret)
            .json(&body)
            .await
            .assert_ok()
            .assert_json_path(
                "features.checkout-redesign",
                json!({ "value": false, "reason": "default" }),
            );
    }

    Ok(())
}

#[laravel::test]
async fn an_admin_session_is_not_a_key(app: Application) -> laravel::Result<()> {
    create!(User::factory() { email: "admin@example.com", password: "correct-horse" }).await?;

    let signed_in = app
        .post("/login")
        .form([("email", "admin@example.com"), ("password", "correct-horse")])
        .await;
    signed_in.assert_redirect_to("/dashboard");

    app.get("/dashboard").with_cookies_from(&signed_in).await.assert_ok();

    app.post(EVALUATIONS)
        .with_cookies_from(&signed_in)
        .json(json!({ "attributes": {} }))
        .await
        .assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn a_scoped_key_evaluates_only_its_projects_flags(app: Application) -> laravel::Result<()> {
    let production = create!(Environment::factory() { key: "production" }).await?;
    let checkout = create!(Project::factory() { key: "checkout" }).await?;
    let search = create!(Project::factory() { key: "search" }).await?;
    create!(Flag::factory() { key: "checkout-redesign", project_id: Some(checkout.id) }).await?;
    create!(Flag::factory() { key: "fuzzy-search", project_id: Some(search.id) }).await?;
    create!(Flag::factory() { key: "max-upload-mb" }).await?;
    let (_, scoped) = ApiKey::issue(&production, Some(&checkout), "Checkout service").await?;
    let (_, everything) = ApiKey::issue(&production, None, "Platform service").await?;

    app.post(EVALUATIONS)
        .token(scoped)
        .json(json!({ "attributes": {} }))
        .await
        .assert_ok()
        .assert_json_path("environment", "production")
        .assert_json_path(
            "features",
            json!({ "checkout-redesign": { "value": null, "reason": "off" } }),
        );

    app.post(EVALUATIONS)
        .token(everything)
        .json(json!({ "attributes": {} }))
        .await
        .assert_ok()
        .assert_json_path("features.checkout-redesign.reason", "off")
        .assert_json_path("features.fuzzy-search.reason", "off")
        .assert_json_path("features.max-upload-mb.reason", "off");

    Ok(())
}

#[laravel::test]
async fn a_group_rule_answers_as_the_payload_does(app: Application) -> laravel::Result<()> {
    let production = create!(Environment::factory() { key: "production" }).await?;
    let (_, secret) = ApiKey::issue(&production, None, "Checkout service").await?;
    let connection = create!(SdkConnection::factory() { environment: &production }).await?;
    let flag = create!(Flag::factory() { key: "beta-banner", default_value: json!(false) }).await?;
    let row = create!(FlagEnvironment {
        flag: &flag,
        environment: &production,
        enabled: true
    })
    .await?;
    let mut testers = create!(SavedGroup::factory() { key: "beta-testers", ids: Json(vec!["u_1".to_owned()]) }).await?;
    let conditions = Json(vec![Condition::new("id", Operator::InGroup, &["beta-testers"])]);
    let rule = create!(TargetingRule::factory() { flag_environment: &row, conditions, value: json!(true) }).await?;

    let answer = |id: &'static str| {
        let request = app
            .post(EVALUATIONS)
            .token(&secret)
            .json(json!({ "attributes": { "id": id } }));
        async move { request.await.assert_ok().json()["features"]["beta-banner"].clone() }
    };
    let from_payload = |id: &'static str| {
        let request = app.get(format!("/api/sdk/{}", connection.client_key));
        async move {
            let payload: Payload = serde_json::from_str(&request.await.text()).expect("a payload");
            let attributes: Map<String, Value> = serde_json::from_value(json!({ "id": id })).expect("an object");

            serde_json::to_value(evaluate(
                &payload.features["beta-banner"],
                &attributes,
                &payload.saved_groups,
            ))
            .expect("an evaluation serializes")
        }
    };

    let in_group = json!({ "value": true, "reason": "rule", "rule_id": rule.id });
    let outside = json!({ "value": false, "reason": "default" });
    assert_eq!(answer("u_1").await, in_group);
    assert_eq!(answer("u_9").await, outside);
    assert_eq!(from_payload("u_9").await, outside);

    update!(testers {
        ids: Json(vec!["u_1".to_owned(), "u_9".to_owned()])
    })
    .await?;
    app.tick(WATCH).await?;

    assert_eq!(answer("u_9").await, in_group);
    assert_eq!(from_payload("u_9").await, in_group);

    Ok(())
}

#[laravel::test]
async fn evaluations_come_from_the_payload_in_memory(app: Application) -> laravel::Result<()> {
    create!(Environment::factory() { key: "production" }).await?;
    let secret = secret_for("production").await?;
    let off = json!({ "value": null, "reason": "off" });
    let evaluate = || app.post(EVALUATIONS).token(&secret).json(json!({}));
    evaluate().await.assert_ok().assert_json_path("features", json!({}));

    create!(Flag::factory() { key: "checkout" }).await?;
    evaluate().await.assert_ok().assert_json_path("features", json!({}));

    app.tick(WATCH).await?;
    evaluate()
        .await
        .assert_ok()
        .assert_json_path("features", json!({ "checkout": off }));

    Ok(())
}

#[laravel::test]
async fn an_evaluation_builds_nothing_and_leaves_the_cache_alone(app: Application) -> laravel::Result<()> {
    let production = create!(Environment::factory() { key: "production" }).await?;
    let web = Project::factory().create().await?;
    let (_, unscoped) = ApiKey::issue(&production, None, "Checkout service").await?;
    let (_, scoped) = ApiKey::issue(&production, Some(&web), "Checkout service").await?;
    app.tick(WATCH).await?;

    let builds = testing::count_reads_of("flags");
    testing::take_the_cache_down().await?;
    for secret in [unscoped, scoped] {
        app.post(EVALUATIONS)
            .token(&secret)
            .json(json!({}))
            .await
            .assert_ok()
            .assert_nothing_reported();
    }

    assert_eq!(builds.load(Ordering::Relaxed), 0);

    Ok(())
}

#[laravel::test]
async fn an_evaluation_past_the_limit_is_refused(app: Application) -> laravel::Result<()> {
    create!(Environment::factory() { key: "production" }).await?;
    let secret = secret_for("production").await?;
    let evaluate = |secret: &str| app.post(EVALUATIONS).token(secret).json(json!({}));
    let slots = laravel::resolve::<EvaluationSlots>().await?;
    let running: Vec<_> = iter::from_fn(|| slots.0.try_acquire().ok()).collect();

    evaluate(&secret)
        .await
        .assert_service_unavailable()
        .assert_header("retry-after", "1")
        .assert_json_path("message", "Too many evaluations are running. Try again in a second.")
        .assert_nothing_reported();
    // The limit comes first, so requests can't pile up while the database looks for their keys.
    evaluate("sk_unknown").await.assert_service_unavailable();

    drop(running);
    evaluate(&secret).await.assert_ok();
    app.tick("flush-reader-usage").await?;
    assert_eq!(ReaderUsage::query().sole().await?.requests, 1);

    Ok(())
}

#[laravel::test]
async fn each_evaluation_counts_against_its_key(app: Application) -> laravel::Result<()> {
    let now: Timestamp = "2026-12-17T14:25:00Z".parse().expect("a valid time");
    app.travel_to(now);
    let production = create!(Environment::factory() { key: "production" }).await?;
    let (key, secret) = ApiKey::issue(&production, None, "Checkout service").await?;

    app.post(EVALUATIONS).token(&secret).json(json!({})).await.assert_ok();
    app.tick("flush-reader-usage").await?;

    let usage = ReaderUsage::query().get().await?;
    assert_eq!(usage.len(), 1);
    assert_eq!(usage[0].api_key_id, Some(key.id));
    assert_eq!(usage[0].sdk_connection_id, None);
    assert_eq!((usage[0].requests, usage[0].unchanged), (1, 0));
    assert_eq!(ApiKey::find_or_fail(key.id).await?.last_used_at, Some(now));

    Ok(())
}

#[laravel::test]
async fn a_rejected_key_counts_nothing(app: Application) -> laravel::Result<()> {
    app.post(EVALUATIONS)
        .token("sk_0000000000000000000000000000000000000000")
        .json(json!({}))
        .await
        .assert_unauthorized();
    app.tick("flush-reader-usage").await?;

    assert_eq!(ReaderUsage::query().count().await?, 0);

    Ok(())
}
