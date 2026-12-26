use app::actions::revisions::{self, Snapshot};
use app::evaluation::Payload;
use app::listeners::sdk_payloads;
use app::models::{
    ApiKey, Environment, Flag, FlagEnvironment, FlagRevision, Project, RevisionStatus, SavedGroup, SdkConnection,
    TargetingRule, User,
};
use laravel::db::Json;
use laravel::model::{create, update};
use laravel::testing::TestRequest;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const DRAFT: &str = "/flags/checkout-redesign/draft";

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
    app.tick("watch-sdk-payloads").await?;

    Ok(serde_json::from_str(
        &app.get(format!("/api/sdk/{}", connection.client_key)).await.text(),
    )?)
}

async fn api_evaluation(app: &Application, environment: &Environment, attributes: Value) -> Value {
    let (_, secret) = ApiKey::issue(environment, None, "Checkout service")
        .await
        .expect("a key is issued");
    app.tick("watch-sdk-payloads").await.expect("the payloads are built");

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
    assert_eq!(
        in_production.features["checkout-redesign"].default_value,
        Some(json!(false))
    );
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
        .equals("revision.number", 2)
        .equals("revision.flag_environments.0.targeting_rules.0.id", copy.id)
        .equals("revision.flag_environments.0.targeting_rules.0.origin_id", brazil.id)
        .flash(
            "evaluations",
            json!([{ "environment_id": production.id, "value": true, "reason": "rule", "rule_id": brazil.id }]),
        );

    Ok(())
}

/// `checkout-redesign`, default `false`, live and on in `production` with two rules, the
/// second rolled out to 25%. `staging` exists with no row.
async fn checkout_live() -> laravel::Result<(Flag, Vec<TargetingRule>)> {
    let flag = create!(Flag::factory() { key: "checkout-redesign" }).await?;
    let production = create!(Environment::factory() { key: "production" }).await?;
    create!(Environment::factory() { key: "staging" }).await?;
    let row = create!(FlagEnvironment::factory() { flag: &flag, environment: &production }).await?;
    let brazil = create!(TargetingRule::factory() { flag_environment: &row }).await?;
    let pro = create!(TargetingRule::factory().rollout(25) {
        flag_environment: &row,
        position: 2,
        conditions: Json(vec![]),
    })
    .await?;

    Ok((Flag::find_or_fail(flag.id).await?, vec![brazil, pro]))
}

const PRODUCTION_RULES: &str = "/flags/checkout-redesign/environments/production/rules";

async fn draft_of(flag: &Flag) -> laravel::Result<FlagRevision> {
    let draft = revisions::open_draft(flag).await?.expect("the flag has a draft");

    FlagRevision::find_with_rows(draft.id).await
}

fn rows_of(revision: &FlagRevision) -> &[FlagEnvironment] {
    &revision.flag_environments
}

/// The draft's copy of a live rule, found by its origin.
fn copy_of<'a>(draft: &'a FlagRevision, rule: &TargetingRule) -> Option<&'a TargetingRule> {
    rows_of(draft)
        .iter()
        .flat_map(|row| row.targeting_rules.iter())
        .find(|copy| copy.origin_id == rule.origin_id)
}

fn toggle_staging(app: &Application) -> TestRequest {
    app.put("/flags/checkout-redesign/environments/staging")
        .json(json!({ "enabled": true }))
}

#[laravel::test]
async fn the_first_change_opens_a_draft_copying_the_live_revision(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let (flag, rules) = checkout_live().await?;
    let staging = environment("staging").await?;
    let before = payload(&app, &staging).await?;
    let version = sdk_payloads::version().await?;

    toggle_staging(&app)
        .acting_as(&editor)
        .await
        .assert_redirect_to("/flags/checkout-redesign");

    let draft = draft_of(&flag).await?;
    assert_eq!(draft.number, 2);
    assert_eq!(draft.status, RevisionStatus::Draft);
    assert_eq!(draft.created_by, Some(editor.id));
    assert_eq!(draft.default_value, json!(false));
    let production = environment("production").await?;
    let copied: Vec<_> = rows_of(&draft)
        .iter()
        .map(|row| (row.environment_id, row.enabled, row.targeting_rules.len()))
        .collect();
    assert_eq!(copied, [(production.id, true, 2), (staging.id, true, 0)]);
    for rule in &rules {
        let copy = copy_of(&draft, rule).expect("every live rule is copied");
        assert_ne!(copy.id, rule.id);
        assert_eq!(
            (copy.position, &copy.conditions, copy.rollout_percentage),
            (rule.position, &rule.conditions, rule.rollout_percentage)
        );
    }

    let live = FlagRevision::find_with_rows(flag.live_revision_id()?).await?;
    assert_eq!(rows_of(&live).len(), 1);
    assert_eq!(sdk_payloads::version().await?, version);
    let after = payload(&app, &staging).await?;
    assert_eq!(
        after.features["checkout-redesign"],
        before.features["checkout-redesign"]
    );
    assert_eq!(
        api_evaluation(&app, &staging, json!({})).await,
        json!({ "value": null, "reason": "off" })
    );

    Ok(())
}

#[laravel::test]
async fn later_changes_by_anyone_land_in_the_same_draft(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let admin = User::factory().create().await?;
    let (flag, _) = checkout_live().await?;

    toggle_staging(&app).acting_as(&editor).await;
    app.post(PRODUCTION_RULES)
        .acting_as(&admin)
        .json(json!({ "conditions": [], "value": "true" }))
        .await
        .assert_redirect_to("/flags/checkout-redesign");

    assert_eq!(revisions_of(&flag).await?.len(), 2);
    let draft = draft_of(&flag).await?;
    assert_eq!(draft.created_by, Some(editor.id));
    assert_eq!(rows_of(&draft)[0].targeting_rules.len(), 3);

    Ok(())
}

#[laravel::test]
async fn a_page_loaded_before_the_draft_changes_the_drafts_copies(app: Application) -> laravel::Result<()> {
    let user = User::factory().editor().create().await?;
    let (flag, rules) = checkout_live().await?;
    let (brazil, pro) = (&rules[0], &rules[1]);
    toggle_staging(&app).acting_as(&user).await;

    app.put(format!("{PRODUCTION_RULES}/{}", brazil.id))
        .acting_as(&user)
        .json(json!({ "conditions": [], "value": "false" }))
        .await
        .assert_redirect_to("/flags/checkout-redesign");
    app.put(format!("{PRODUCTION_RULES}/{}/rollout", pro.id))
        .acting_as(&user)
        .json(json!({ "rollout_percentage": "50" }))
        .await
        .assert_redirect_to("/flags/checkout-redesign");
    app.put(format!("{PRODUCTION_RULES}/{}/position", pro.id))
        .acting_as(&user)
        .json(json!({ "direction": "up" }))
        .await
        .assert_redirect_to("/flags/checkout-redesign");

    let draft = draft_of(&flag).await?;
    let (brazil_copy, pro_copy) = (
        copy_of(&draft, brazil).expect("a copy"),
        copy_of(&draft, pro).expect("a copy"),
    );
    assert_eq!(brazil_copy.value, json!(false));
    assert_eq!(pro_copy.rollout_percentage, Some(50));
    assert_eq!((pro_copy.position, brazil_copy.position), (1, 2));
    for rule in &rules {
        let live = TargetingRule::find_or_fail(rule.id).await?;
        assert_eq!(
            (live.position, &live.value, live.rollout_percentage),
            (rule.position, &rule.value, rule.rollout_percentage)
        );
    }

    app.delete(format!("{PRODUCTION_RULES}/{}", brazil.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/flags/checkout-redesign");

    assert!(copy_of(&draft_of(&flag).await?, brazil).is_none());
    assert!(TargetingRule::find(brazil.id).await?.is_some());

    Ok(())
}

#[laravel::test]
async fn a_rule_deleted_in_the_draft_is_not_found(app: Application) -> laravel::Result<()> {
    let user = User::factory().editor().create().await?;
    let (_, rules) = checkout_live().await?;
    let url = format!("{PRODUCTION_RULES}/{}", rules[0].id);

    app.delete(&url)
        .acting_as(&user)
        .await
        .assert_redirect_to("/flags/checkout-redesign");

    app.put(&url)
        .acting_as(&user)
        .json(json!({ "conditions": [], "value": "false" }))
        .await
        .assert_not_found();
    app.delete(&url).acting_as(&user).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn a_write_that_fails_opens_no_draft(app: Application) -> laravel::Result<()> {
    let user = User::factory().editor().create().await?;
    let (flag, _) = checkout_live().await?;
    let other = FlagEnvironment::factory().create().await?;
    let foreign = create!(TargetingRule::factory() { flag_environment: &other }).await?;

    app.put(format!("{PRODUCTION_RULES}/{}", foreign.id))
        .acting_as(&user)
        .json(json!({ "conditions": [], "value": "false" }))
        .await
        .assert_not_found();
    app.put(format!("{PRODUCTION_RULES}/{}/rollout", foreign.id))
        .acting_as(&user)
        .json(json!({ "rollout_percentage": "50" }))
        .await
        .assert_not_found();

    assert_eq!(revisions_of(&flag).await?.len(), 1);

    Ok(())
}

#[laravel::test]
async fn details_save_at_once_and_a_new_default_value_goes_to_the_draft(app: Application) -> laravel::Result<()> {
    let user = User::factory().editor().create().await?;
    let (flag, _) = checkout_live().await?;
    let project = Project::factory().create().await?;

    app.put("/flags/checkout-redesign")
        .acting_as(&user)
        .json(json!({ "description": "Relabeled.", "project_id": project.id }))
        .await
        .assert_redirect_to("/flags/checkout-redesign");

    let saved = Flag::find_or_fail(flag.id).await?;
    assert_eq!(saved.description.as_deref(), Some("Relabeled."));
    assert_eq!(saved.project_id, Some(project.id));
    assert_eq!(revisions_of(&flag).await?.len(), 1, "details open no draft");

    app.put("/flags/checkout-redesign/default-value")
        .acting_as(&user)
        .json(json!({ "default_value": "true" }))
        .follow_redirects()
        .await
        .assert_inertia()
        .equals("draft.default_value", true)
        .equals("live.default_value", false);

    let saved = Flag::find_or_fail(flag.id).await?;
    assert_eq!(saved.default_value, json!(false));

    Ok(())
}

#[laravel::test]
async fn discarding_leaves_the_live_revision_and_the_next_change_opens_a_new_draft(
    app: Application,
) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let (flag, _) = checkout_live().await?;
    toggle_staging(&app).acting_as(&editor).await;
    let version = sdk_payloads::version().await?;

    app.delete("/flags/checkout-redesign/revisions/2")
        .acting_as(&editor)
        .await
        .assert_redirect_to("/flags/checkout-redesign");

    let statuses: Vec<_> = revisions_of(&flag)
        .await?
        .into_iter()
        .map(|revision| revision.status)
        .collect();
    assert_eq!(statuses, [RevisionStatus::Published, RevisionStatus::Discarded]);
    assert!(revisions::open_draft(&flag).await?.is_none());
    let live = FlagRevision::find_with_rows(flag.live_revision_id()?).await?;
    assert_eq!(rows_of(&live).len(), 1);
    assert_eq!(sdk_payloads::version().await?, version);

    toggle_staging(&app).acting_as(&editor).await;

    assert_eq!(draft_of(&flag).await?.number, 3);

    Ok(())
}

#[laravel::test]
async fn only_an_open_draft_can_be_discarded(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let viewer = User::factory().viewer().create().await?;
    let (flag, _) = checkout_live().await?;
    let other = create!(Flag::factory() { key: "other" }).await?;
    create!(FlagRevision {
        flag: &other,
        number: 2,
        status: RevisionStatus::Draft,
        default_value: json!(false),
    })
    .await?;

    for number in [1, 2, 9] {
        app.delete(format!("/flags/checkout-redesign/revisions/{number}"))
            .acting_as(&admin)
            .await
            .assert_not_found();
    }

    toggle_staging(&app).acting_as(&admin).await;
    app.delete("/flags/checkout-redesign/revisions/2")
        .acting_as(&viewer)
        .await
        .assert_forbidden();

    assert_eq!(draft_of(&flag).await?.number, 2);
    assert!(revisions::open_draft(&other).await?.is_some());

    Ok(())
}

/// What every tab of a flag in no project says above its own content.
fn header(live: i32, draft: Option<(i32, usize)>, viewing_live: bool) -> Value {
    json!({
        "project": null,
        "live": live,
        "draft": draft.map(|(number, changes)| json!({ "number": number, "changes": changes })),
        "viewing_live": viewing_live,
    })
}

#[laravel::test]
async fn every_tab_has_the_same_header(app: Application) -> laravel::Result<()> {
    let viewer = User::factory().viewer().create().await?;
    let editor = User::factory().editor().create().await?;
    checkout_live().await?;
    let tabs = [
        "/flags/checkout-redesign",
        DRAFT,
        "/flags/checkout-redesign/evaluations/create",
        "/flags/checkout-redesign/revisions",
    ];

    for tab in tabs {
        app.get(tab)
            .acting_as(&viewer)
            .await
            .assert_inertia()
            .equals("flag.key", "checkout-redesign")
            .equals("header", header(1, None, false));
    }

    toggle_staging(&app).acting_as(&editor).await;
    for tab in tabs {
        app.get(tab)
            .acting_as(&viewer)
            .await
            .assert_inertia()
            .equals("header", header(1, Some((2, 1)), false));
    }

    Ok(())
}

#[laravel::test]
async fn the_live_view_counts_only_while_a_draft_is_open(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    checkout_live().await?;
    let viewing_live = async |query: &str| {
        let page = app
            .get(format!("/flags/checkout-redesign{query}"))
            .acting_as(&editor)
            .await
            .assert_inertia();

        page.prop("header.viewing_live").cloned()
    };
    assert_eq!(viewing_live("?view=live").await, Some(json!(false)));

    toggle_staging(&app).acting_as(&editor).await;
    assert_eq!(viewing_live("?view=live").await, Some(json!(true)));
    assert_eq!(viewing_live("?view=nope").await, Some(json!(false)));
    assert_eq!(viewing_live("").await, Some(json!(false)));

    Ok(())
}

#[laravel::test]
async fn the_flag_page_shows_the_draft_and_how_many_changes_it_holds(app: Application) -> laravel::Result<()> {
    let user = User::factory().editor().create().await?;
    let (_, rules) = checkout_live().await?;

    app.get("/flags/checkout-redesign")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("draft", Value::Null)
        .equals("header", header(1, None, false));

    toggle_staging(&app).acting_as(&user).await;
    app.put(format!("{PRODUCTION_RULES}/{}", rules[0].id))
        .acting_as(&user)
        .json(json!({ "conditions": [], "value": "false" }))
        .await;

    app.get("/flags/checkout-redesign")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("draft.number", 2)
        .equals("draft.status", "draft")
        .has_count("draft.flag_environments", 2)
        .equals("draft.flag_environments.0.targeting_rules.0.value", false)
        .equals("header", header(1, Some((2, 2)), false))
        .equals("live.number", 1)
        .has_count("live.flag_environments", 1);

    Ok(())
}

#[laravel::test]
async fn test_attributes_evaluate_the_revision_of_the_open_tab(app: Application) -> laravel::Result<()> {
    let user = User::factory().editor().create().await?;
    checkout_live().await?;
    toggle_staging(&app).acting_as(&user).await;
    app.put("/flags/checkout-redesign/default-value")
        .acting_as(&user)
        .json(json!({ "default_value": "true" }))
        .await;
    let (production, staging) = (environment("production").await?, environment("staging").await?);
    let evaluate = |revision: Option<i32>| {
        let mut body = json!({ "attributes": r#"{"country": "US"}"# });
        if let Some(number) = revision {
            body["revision"] = json!(number);
        }

        app.post("/flags/checkout-redesign/evaluations")
            .acting_as(&user)
            .json(body)
            .follow_redirects()
    };

    evaluate(None).await.assert_inertia().flash(
        "evaluations",
        json!([
            { "environment_id": production.id, "value": false, "reason": "default" },
            { "environment_id": staging.id, "value": null, "reason": "off" },
        ]),
    );
    evaluate(Some(2)).await.assert_inertia().flash(
        "evaluations",
        json!([
            { "environment_id": production.id, "value": true, "reason": "default" },
            { "environment_id": staging.id, "value": true, "reason": "default" },
        ]),
    );
    evaluate(Some(9)).await.assert_not_found();

    Ok(())
}

fn publish(app: &Application, number: i32) -> TestRequest {
    app.post(format!("/flags/checkout-redesign/revisions/{number}/publications"))
        .json(json!({ "comment": "Turn on in staging" }))
}

async fn protect(key: &str) -> laravel::Result<()> {
    let mut environment = environment(key).await?;
    update!(environment { protected: true }).await?;

    Ok(())
}

#[laravel::test]
async fn publishing_makes_the_draft_live_and_bumps_the_version_once(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let (flag, _) = checkout_live().await?;
    toggle_staging(&app).acting_as(&editor).await;
    app.put("/flags/checkout-redesign/default-value")
        .acting_as(&editor)
        .json(json!({ "default_value": "true" }))
        .await;
    let staging = environment("staging").await?;
    payload(&app, &staging).await?;
    let version = sdk_payloads::version().await?;

    publish(&app, 2)
        .acting_as(&editor)
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Flags/Show")
        .flash("published", 2)
        .equals("draft", Value::Null)
        .equals("live.number", 2);

    assert_eq!(sdk_payloads::version().await?, version + 1);
    let published = flag
        .revisions()
        .filter(FlagRevision::number.eq(2))
        .first_or_fail()
        .await?;
    assert_eq!(published.status, RevisionStatus::Published);
    assert_eq!(published.published_by, Some(editor.id));
    assert!(published.published_at.is_some());
    assert_eq!(published.comment.as_deref(), Some("Turn on in staging"));
    let flag = Flag::find_or_fail(flag.id).await?;
    assert_eq!(flag.published_revision_id, Some(published.id));
    assert_eq!(flag.default_value, json!(true));

    let in_staging = payload(&app, &staging).await?;
    assert!(in_staging.features["checkout-redesign"].enabled);
    assert_eq!(
        in_staging.features["checkout-redesign"].default_value,
        Some(json!(true))
    );
    assert_eq!(
        api_evaluation(&app, &staging, json!({})).await,
        json!({ "value": true, "reason": "default" })
    );

    Ok(())
}

#[laravel::test]
async fn only_an_admin_publishes_a_draft_that_reaches_a_protected_environment(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let admin = User::factory().create().await?;
    let (flag, rules) = checkout_live().await?;
    protect("production").await?;
    app.put(format!("{PRODUCTION_RULES}/{}", rules[0].id))
        .acting_as(&editor)
        .json(json!({ "conditions": [], "value": "false" }))
        .await;

    publish(&app, 2).acting_as(&editor).await.assert_forbidden();
    assert_eq!(draft_of(&flag).await?.number, 2);

    publish(&app, 2)
        .acting_as(&admin)
        .await
        .assert_redirect_to("/flags/checkout-redesign");
    assert!(revisions::open_draft(&flag).await?.is_none());
    assert_eq!(
        Flag::find_or_fail(flag.id).await?.live_revision_id()?,
        draft_id(&flag, 2).await?
    );

    Ok(())
}

async fn draft_id(flag: &Flag, number: i32) -> laravel::Result<u64> {
    Ok(flag
        .revisions()
        .filter(FlagRevision::number.eq(number))
        .first_or_fail()
        .await?
        .id)
}

#[laravel::test]
async fn a_new_default_value_reaches_the_protected_environments_where_the_flag_is_on(
    app: Application,
) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    checkout_live().await?;
    protect("production").await?;
    app.put("/flags/checkout-redesign/default-value")
        .acting_as(&editor)
        .json(json!({ "default_value": "true" }))
        .await;

    publish(&app, 2).acting_as(&editor).await.assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn only_a_draft_with_changes_can_be_published(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let viewer = User::factory().viewer().create().await?;
    let (flag, _) = checkout_live().await?;
    for enabled in [true, false] {
        app.put("/flags/checkout-redesign/environments/staging")
            .acting_as(&editor)
            .json(json!({ "enabled": enabled }))
            .await;
    }

    publish(&app, 2).acting_as(&editor).await.assert_unprocessable();
    publish(&app, 1).acting_as(&editor).await.assert_not_found();
    publish(&app, 9).acting_as(&editor).await.assert_not_found();

    toggle_staging(&app).acting_as(&editor).await;
    publish(&app, 2).acting_as(&viewer).await.assert_forbidden();
    assert_eq!(draft_of(&flag).await?.number, 2);

    Ok(())
}

#[laravel::test]
async fn after_a_publish_the_next_change_copies_the_new_live_revision(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let (flag, _) = checkout_live().await?;
    toggle_staging(&app).acting_as(&editor).await;
    publish(&app, 2).acting_as(&editor).await;

    app.put("/flags/checkout-redesign/environments/production")
        .acting_as(&editor)
        .json(json!({ "enabled": false }))
        .await;

    let draft = draft_of(&flag).await?;
    assert_eq!(draft.number, 3);
    let states: Vec<_> = rows_of(&draft).iter().map(|row| row.enabled).collect();
    assert_eq!(states, [false, true], "production off, and staging on as published");

    Ok(())
}

#[laravel::test]
async fn the_review_page_lists_the_drafts_changes_by_environment(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let viewer = User::factory().viewer().create().await?;
    let (_, rules) = checkout_live().await?;
    toggle_staging(&app).acting_as(&editor).await;
    app.put(format!("{PRODUCTION_RULES}/{}", rules[0].id))
        .acting_as(&editor)
        .json(json!({ "conditions": [], "value": "false" }))
        .await;

    app.get(DRAFT)
        .acting_as(&editor)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Flags/Draft")
        .equals("review.draft.number", 2)
        .equals("review.draft.creator.name", editor.name.as_str())
        .equals("header.live", 1)
        .has_count("review.changes", 2)
        .equals("review.changes.0.kind", "rule_edited")
        .equals("review.changes.0.number", 1)
        .equals("review.changes.0.to.value", false)
        .equals("review.changes.1.kind", "switch")
        .equals("review.changes.1.to", true)
        .equals("review.blocked_by", json!([]))
        .has_count("environments", 2);
    app.get(DRAFT).acting_as(&viewer).await.assert_ok();
    app.get("/flags/checkout-redesign/revisions/2")
        .acting_as(&viewer)
        .await
        .assert_redirect_to(DRAFT);
    app.get("/flags/checkout-redesign/revisions/9")
        .acting_as(&editor)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn the_review_page_says_what_the_draft_reaches_and_who_published_the_live_revision(
    app: Application,
) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let admin = User::factory().create().await?;
    checkout_live().await?;
    let review = async || {
        let page = app.get(DRAFT).acting_as(&editor).await.assert_inertia();

        page.prop("review").cloned().expect("a draft is open")
    };

    toggle_staging(&app).acting_as(&editor).await;
    let first = review().await;
    assert_eq!(first["reaches"], json!(["staging"]));
    assert_eq!(first["live"]["publisher"], Value::Null, "nobody published revision 1");

    publish(&app, 2).acting_as(&admin).await;
    app.put("/flags/checkout-redesign/default-value")
        .acting_as(&editor)
        .json(json!({ "default_value": "true" }))
        .await;
    let second = review().await;
    assert_eq!(second["reaches"], json!(["production", "staging"]));
    assert_eq!(second["live"]["publisher"], json!(admin.name));
    assert!(second["live"]["published_at"].is_string());

    Ok(())
}

#[laravel::test]
async fn the_pages_that_list_changes_name_the_saved_groups(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let admin = User::factory().create().await?;
    checkout_with_a_history(&app, &editor, &admin).await?;
    create!(SavedGroup::factory() { key: "beta-testers", name: "Beta testers" }).await?;

    for page in [DRAFT, "/flags/checkout-redesign/revisions/3"] {
        app.get(page)
            .acting_as(&editor)
            .await
            .assert_inertia()
            .has_count("saved_groups", 1)
            .equals("saved_groups.0.name", "Beta testers");
    }

    Ok(())
}

#[laravel::test]
async fn without_a_draft_theres_nothing_to_review(app: Application) -> laravel::Result<()> {
    let viewer = User::factory().viewer().create().await?;
    let editor = User::factory().editor().create().await?;
    checkout_live().await?;
    let review = async || {
        let page = app.get(DRAFT).acting_as(&viewer).await.assert_inertia();

        page.component("Flags/Draft").prop("review").cloned()
    };
    assert_eq!(review().await, Some(Value::Null));

    toggle_staging(&app).acting_as(&editor).await;
    publish(&app, 2).acting_as(&editor).await;
    assert_eq!(review().await, Some(Value::Null));

    Ok(())
}

#[laravel::test]
async fn the_review_page_names_the_protected_environments_an_editor_cant_publish(
    app: Application,
) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let admin = User::factory().create().await?;
    let (_, rules) = checkout_live().await?;
    protect("production").await?;
    app.put(format!("{PRODUCTION_RULES}/{}", rules[0].id))
        .acting_as(&editor)
        .json(json!({ "conditions": [], "value": "false" }))
        .await;

    for (user, blocked_by) in [(&editor, json!(["production"])), (&admin, json!([]))] {
        app.get(DRAFT)
            .acting_as(user)
            .await
            .assert_inertia()
            .equals("review.blocked_by", blocked_by);
    }

    Ok(())
}

/// Revision 2 published by the admin, 3 discarded, and draft 4 open, all from `checkout_live`.
async fn checkout_with_a_history(
    app: &Application,
    editor: &User,
    admin: &User,
) -> laravel::Result<Vec<TargetingRule>> {
    let (_, rules) = checkout_live().await?;
    toggle_staging(app).acting_as(editor).await;
    publish(app, 2).acting_as(admin).await;
    app.put(format!("{PRODUCTION_RULES}/{}", rules[0].id))
        .acting_as(editor)
        .json(json!({ "conditions": [], "value": "false" }))
        .await;
    app.delete("/flags/checkout-redesign/revisions/3")
        .acting_as(editor)
        .await;
    app.put("/flags/checkout-redesign/environments/production")
        .acting_as(editor)
        .json(json!({ "enabled": false }))
        .await;

    Ok(rules)
}

#[laravel::test]
async fn the_history_lists_every_revision_newest_first(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let admin = create!(User::factory() { name: "Test User" }).await?;
    let viewer = User::factory().viewer().create().await?;
    checkout_with_a_history(&app, &editor, &admin).await?;

    app.get("/flags/checkout-redesign/revisions")
        .acting_as(&viewer)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Flags/Revisions/Index")
        .equals("flag.key", "checkout-redesign")
        .has_count("revisions", 4)
        .equals("revisions.0.number", 4)
        .equals("revisions.0.status", "draft")
        .equals("revisions.0.creator", editor.name.as_str())
        .equals("revisions.0.summary", "production: switched off")
        .equals("revisions.1.number", 3)
        .equals("revisions.1.status", "discarded")
        .equals("revisions.1.summary", "production: 1 rule changed")
        .equals("revisions.2.number", 2)
        .equals("revisions.2.status", "published")
        .equals("revisions.2.publisher", "Test User")
        .equals("revisions.2.comment", "Turn on in staging")
        .equals("revisions.2.summary", "staging: switched on")
        .equals("revisions.3.number", 1)
        .equals("revisions.3.creator", Value::Null)
        .equals("revisions.3.summary", "Created");

    Ok(())
}

#[laravel::test]
async fn a_past_revision_compares_with_the_one_published_before_it(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let admin = User::factory().create().await?;
    checkout_with_a_history(&app, &editor, &admin).await?;

    app.get("/flags/checkout-redesign/revisions/3")
        .acting_as(&editor)
        .await
        .assert_inertia()
        .equals("revision.status", "discarded")
        .equals("base.number", 2)
        .has_count("changes", 1)
        .equals("changes.0.kind", "rule_edited");
    app.get("/flags/checkout-redesign/revisions/1")
        .acting_as(&editor)
        .await
        .assert_inertia()
        .equals("base", Value::Null)
        .has_count("changes", 3)
        .equals("changes.0.kind", "switch")
        .equals("changes.1.kind", "rule_added");

    Ok(())
}

fn restore(app: &Application, number: i32) -> TestRequest {
    app.post(format!("/flags/checkout-redesign/revisions/{number}/restorations"))
}

#[laravel::test]
async fn restoring_opens_a_draft_equal_to_the_old_revision(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let admin = User::factory().create().await?;
    let (flag, rules) = checkout_live().await?;
    let staging = environment("staging").await?;
    let first = payload(&app, &staging).await?;
    toggle_staging(&app).acting_as(&editor).await;
    publish(&app, 2).acting_as(&admin).await;

    restore(&app, 1).acting_as(&editor).await.assert_redirect_to(DRAFT);

    let draft = draft_of(&flag).await?;
    assert_eq!(draft.number, 3);
    assert_eq!(draft.created_by, Some(editor.id));
    let one = flag
        .revisions()
        .filter(FlagRevision::number.eq(1))
        .first_or_fail()
        .await?;
    let one = FlagRevision::find_with_rows(one.id).await?;
    assert_eq!(revisions::diff(&Snapshot::from(&one), &Snapshot::from(&draft)), []);
    for rule in &rules {
        assert!(copy_of(&draft, rule).is_some(), "the restored rule keeps its origin");
    }
    app.get(DRAFT)
        .acting_as(&editor)
        .await
        .assert_inertia()
        .equals("header.live", 2)
        .has_count("review.changes", 1)
        .equals("review.changes.0.kind", "switch")
        .equals("review.changes.0.to", false);

    publish(&app, 3)
        .acting_as(&editor)
        .await
        .assert_redirect_to("/flags/checkout-redesign");
    let again = payload(&app, &staging).await?;
    assert_eq!(again.features["checkout-redesign"], first.features["checkout-redesign"]);

    Ok(())
}

#[laravel::test]
async fn only_a_past_published_revision_can_be_restored_and_only_without_a_draft(
    app: Application,
) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let admin = User::factory().create().await?;
    let viewer = User::factory().viewer().create().await?;
    let (flag, _) = checkout_live().await?;
    toggle_staging(&app).acting_as(&editor).await;
    publish(&app, 2).acting_as(&admin).await;

    restore(&app, 1).acting_as(&viewer).await.assert_forbidden();
    restore(&app, 2).acting_as(&editor).await.assert_not_found();
    restore(&app, 9).acting_as(&editor).await.assert_not_found();

    app.put("/flags/checkout-redesign/environments/production")
        .acting_as(&editor)
        .json(json!({ "enabled": false }))
        .await;
    restore(&app, 1).acting_as(&editor).await.assert_status(409);
    restore(&app, 3).acting_as(&editor).await.assert_not_found();
    app.delete("/flags/checkout-redesign/revisions/3")
        .acting_as(&editor)
        .await;
    restore(&app, 3).acting_as(&editor).await.assert_not_found();

    assert_eq!(revisions_of(&flag).await?.len(), 3);

    Ok(())
}

#[laravel::test]
async fn the_review_page_offers_restore_on_a_past_published_revision(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let admin = User::factory().create().await?;
    checkout_live().await?;
    toggle_staging(&app).acting_as(&editor).await;
    publish(&app, 2).acting_as(&admin).await;
    let page = |number: i32| {
        app.get(format!("/flags/checkout-redesign/revisions/{number}"))
            .acting_as(&editor)
    };

    page(1)
        .await
        .assert_inertia()
        .equals("restorable", true)
        .equals("header.draft", Value::Null);
    page(2).await.assert_inertia().equals("restorable", false);

    toggle_staging(&app).acting_as(&editor).await;
    app.put("/flags/checkout-redesign/environments/staging")
        .acting_as(&editor)
        .json(json!({ "enabled": false }))
        .await;
    page(1).await.assert_inertia().equals("header.draft.number", 3);

    Ok(())
}
