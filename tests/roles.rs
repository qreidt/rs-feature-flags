use app::actions::revisions;
use app::models::{ApiKey, Environment, Flag, FlagEnvironment, FlagRevision, SdkConnection, TargetingRule, User};
use laravel::db::Json;
use laravel::model::{create, update};
use laravel::testing::TestRequest;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// A flag with one rule in `staging`, a connection and a key there: one record of everything a
/// role might change.
struct World {
    flag: Flag,
    rule: TargetingRule,
    connection: SdkConnection,
    key: ApiKey,
}

async fn world() -> laravel::Result<World> {
    let staging = create!(Environment::factory() { key: "staging" }).await?;
    let flag = create!(Flag::factory() {
        key: "checkout",
        description: "The checkout flow.",
    })
    .await?;
    let row = create!(FlagEnvironment {
        flag: &flag,
        environment: &staging,
        enabled: false,
    })
    .await?;
    let rule = create!(TargetingRule::factory().rollout(25) {
        flag_environment: &row,
        conditions: Json(vec![]),
    })
    .await?;
    let connection = create!(SdkConnection::factory() {
        name: "Web app",
        environment: &staging,
    })
    .await?;
    let (key, _) = ApiKey::issue(&staging, None, "Checkout service").await?;

    Ok(World {
        flag,
        rule,
        connection,
        key,
    })
}

const RULES: &str = "/flags/checkout/environments/staging/rules";

fn rule_url(world: &World) -> String {
    format!("{RULES}/{}", world.rule.id)
}

fn new_rule() -> Value {
    json!({ "conditions": [], "value": "true" })
}

/// Every route that writes, each with a body that would succeed for an admin.
fn writes(app: &Application, world: &World) -> Vec<TestRequest> {
    let rule = rule_url(world);
    let connection = format!("/sdk-connections/{}", world.connection.id);

    vec![
        app.post("/flags")
            .json(json!({ "key": "new-flag", "value_type": "boolean", "default_value": "false" })),
        app.put("/flags/checkout")
            .json(json!({ "description": "Changed.", "default_value": "true" })),
        app.delete("/flags/checkout"),
        app.put("/flags/checkout/default-value")
            .json(json!({ "default_value": "true" })),
        app.put("/flags/checkout/environments/staging")
            .json(json!({ "enabled": true })),
        app.post(RULES).json(new_rule()),
        app.put(&rule).json(new_rule()),
        app.delete(&rule),
        app.put(format!("{rule}/position")).json(json!({ "direction": "down" })),
        app.put(format!("{rule}/rollout"))
            .json(json!({ "rollout_percentage": "50" })),
        app.post("/environments").json(json!({ "key": "qa" })),
        app.put("/environments/staging")
            .json(json!({ "description": "Changed." })),
        app.delete("/environments/staging"),
        app.post("/sdk-connections")
            .json(json!({ "name": "Other app", "environment_id": world.key.environment_id })),
        app.put(&connection).json(json!({ "name": "Renamed" })),
        app.delete(&connection),
        app.post("/api-keys")
            .json(json!({ "name": "Other service", "environment_id": world.key.environment_id })),
        app.delete(format!("/api-keys/{}", world.key.id)),
    ]
}

fn form_pages(app: &Application, world: &World) -> Vec<TestRequest> {
    vec![
        app.get("/flags/create"),
        app.get("/flags/checkout/edit"),
        app.get(format!("{RULES}/create")),
        app.get(format!("{}/edit", rule_url(world))),
        app.get("/environments/create"),
        app.get("/environments/staging/edit"),
        app.get("/sdk-connections/create"),
        app.get(format!("/sdk-connections/{}/edit", world.connection.id)),
        app.get("/api-keys/create"),
    ]
}

/// Fails if any of the world's records changed or went away, or if anything was added.
async fn assert_unchanged(world: &World) -> laravel::Result<()> {
    let flag = Flag::find_or_fail(world.flag.id).await?;
    assert_eq!(flag.description.as_deref(), Some("The checkout flow."));
    assert_eq!(Flag::query().count().await?, 1);

    let rule = TargetingRule::find_or_fail(world.rule.id).await?;
    assert_eq!(rule.rollout_percentage, Some(25));
    assert_eq!(TargetingRule::query().count().await?, 1);
    assert!(!FlagEnvironment::query().first().await?.expect("the row").enabled);
    assert_eq!(FlagRevision::query().count().await?, 1, "no draft opened");

    let environment = Environment::first_where(Environment::key.eq("staging")).await?;
    assert!(environment.is_some_and(|environment| environment.description.is_some()));
    assert_eq!(Environment::query().count().await?, 1);

    assert_eq!(SdkConnection::find_or_fail(world.connection.id).await?.name, "Web app");
    assert_eq!(SdkConnection::query().count().await?, 1);
    assert_eq!(ApiKey::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn a_viewer_gets_a_403_from_every_write_route(app: Application) -> laravel::Result<()> {
    let viewer = User::factory().viewer().create().await?;
    let world = world().await?;

    for request in writes(&app, &world) {
        request.acting_as(&viewer).await.assert_forbidden();
    }

    assert_unchanged(&world).await
}

#[laravel::test]
async fn a_viewer_gets_a_403_from_every_form_page(app: Application) -> laravel::Result<()> {
    let viewer = User::factory().viewer().create().await?;
    let world = world().await?;

    for request in form_pages(&app, &world) {
        request.acting_as(&viewer).await.assert_forbidden();
    }

    Ok(())
}

#[laravel::test]
async fn a_viewer_still_reads_every_page(app: Application) -> laravel::Result<()> {
    let viewer = User::factory().viewer().create().await?;
    let world = world().await?;

    for url in [
        "/dashboard".to_string(),
        "/flags".to_string(),
        "/flags/checkout".to_string(),
        "/environments".to_string(),
        "/sdk-connections".to_string(),
        format!("/sdk-connections/{}", world.connection.id),
        "/api-keys".to_string(),
    ] {
        app.get(&url).acting_as(&viewer).await.assert_ok();
    }

    Ok(())
}

#[laravel::test]
async fn a_viewer_can_still_test_attributes(app: Application) -> laravel::Result<()> {
    let viewer = User::factory().viewer().create().await?;
    world().await?;

    app.post("/flags/checkout/evaluations")
        .acting_as(&viewer)
        .json(json!({ "attributes": r#"{"id": "u_1"}"# }))
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Flags/Evaluations/Create")
        .flash("evaluations.0.reason", "off");

    Ok(())
}

#[laravel::test]
async fn an_editor_changes_flags_rules_and_connections(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let world = world().await?;
    let rule = rule_url(&world);

    let pages = [
        app.get("/flags/create"),
        app.get("/flags/checkout/edit"),
        app.get(format!("{RULES}/create")),
        app.get(format!("{rule}/edit")),
        app.get("/sdk-connections/create"),
        app.get(format!("/sdk-connections/{}/edit", world.connection.id)),
    ];
    for request in pages {
        request.acting_as(&editor).await.assert_ok();
    }

    let writes = [
        app.post("/flags")
            .json(json!({ "key": "new-flag", "value_type": "boolean", "default_value": "false" })),
        app.put("/flags/checkout")
            .json(json!({ "description": "Changed.", "default_value": "true" })),
        app.put("/flags/checkout/default-value")
            .json(json!({ "default_value": "true" })),
        app.put("/flags/checkout/environments/staging")
            .json(json!({ "enabled": true })),
        app.post(RULES).json(new_rule()),
        app.put(&rule).json(new_rule()),
        app.put(format!("{rule}/position")).json(json!({ "direction": "down" })),
        app.post("/sdk-connections")
            .json(json!({ "name": "Other app", "environment_id": world.key.environment_id })),
        app.put(format!("/sdk-connections/{}", world.connection.id))
            .json(json!({ "name": "Renamed" })),
        app.delete(format!("/sdk-connections/{}", world.connection.id)),
        app.delete(&rule),
        app.delete("/flags/new-flag"),
    ];
    for request in writes {
        request.acting_as(&editor).await.assert_redirect();
    }

    let flag = Flag::find_or_fail(world.flag.id).await?;
    assert_eq!(flag.description.as_deref(), Some("Changed."));
    assert!(Flag::first_where(Flag::key.eq("new-flag")).await?.is_none());
    let draft = revisions::open_draft(&flag).await?.expect("a draft");
    assert_eq!(draft.default_value, json!(true));
    let row = draft.flag_environments().first().await?.expect("the draft's row");
    assert!(row.enabled);
    assert_eq!(row.targeting_rules().count().await?, 1);
    assert_eq!(SdkConnection::query().count().await?, 1);
    assert_eq!(
        SdkConnection::query().first().await?.expect("a connection").name,
        "Other app"
    );

    Ok(())
}

#[laravel::test]
async fn an_editor_changes_a_rollout(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let world = world().await?;

    app.put(format!("{}/rollout", rule_url(&world)))
        .acting_as(&editor)
        .json(json!({ "rollout_percentage": "50" }))
        .await
        .assert_redirect_to("/flags/checkout");

    let draft = revisions::open_draft(&world.flag).await?.expect("a draft");
    let staging = Environment::first_where(Environment::key.eq("staging"))
        .await?
        .expect("staging");
    let copy = revisions::copy_in(&draft, &staging, &world.rule).await?;
    assert_eq!(copy.rollout_percentage, Some(50));

    Ok(())
}

#[laravel::test]
async fn an_editor_gets_a_403_from_environment_and_api_key_writes(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let world = world().await?;

    let denied = [
        app.get("/environments/create"),
        app.post("/environments").json(json!({ "key": "qa" })),
        app.get("/environments/staging/edit"),
        app.put("/environments/staging")
            .json(json!({ "description": "Changed." })),
        app.delete("/environments/staging"),
        app.get("/api-keys/create"),
        app.post("/api-keys")
            .json(json!({ "name": "Other service", "environment_id": world.key.environment_id })),
        app.delete(format!("/api-keys/{}", world.key.id)),
    ];

    for request in denied {
        request.acting_as(&editor).await.assert_forbidden();
    }

    assert_unchanged(&world).await
}

#[laravel::test]
async fn an_admin_changes_environments_and_api_keys(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let world = world().await?;

    app.post("/environments")
        .acting_as(&admin)
        .json(json!({ "key": "qa" }))
        .await
        .assert_redirect_to("/environments");
    app.put("/environments/qa")
        .acting_as(&admin)
        .json(json!({ "description": "Manual checks." }))
        .await
        .assert_redirect_to("/environments");
    app.post("/api-keys")
        .acting_as(&admin)
        .json(json!({ "name": "Other service", "environment_id": world.key.environment_id }))
        .await
        .assert_redirect_to("/api-keys");
    app.delete(format!("/api-keys/{}", world.key.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/api-keys");
    app.delete("/environments/qa")
        .acting_as(&admin)
        .await
        .assert_redirect_to("/environments");

    assert_eq!(Environment::query().count().await?, 1);
    assert_eq!(ApiKey::query().count().await?, 1);
    assert_eq!(ApiKey::query().first().await?.expect("a key").name, "Other service");

    Ok(())
}

#[laravel::test]
async fn pages_share_what_each_role_can_manage(app: Application) -> laravel::Result<()> {
    let cases = [
        (
            User::factory().viewer().create().await?,
            [false, false, false, false, false, false, false, false, false],
        ),
        (
            User::factory().editor().create().await?,
            [true, false, true, false, false, false, true, true, false],
        ),
        (
            User::factory().create().await?,
            [true, true, true, true, true, true, true, true, true],
        ),
    ];

    for (
        user,
        [
            flags,
            environments,
            connections,
            keys,
            users,
            projects,
            groups,
            attributes,
            webhooks,
        ],
    ) in cases
    {
        app.get("/dashboard")
            .acting_as(&user)
            .await
            .assert_inertia()
            .equals("auth.can.manage_flags", flags)
            .equals("auth.can.manage_environments", environments)
            .equals("auth.can.manage_sdk_connections", connections)
            .equals("auth.can.manage_api_keys", keys)
            .equals("auth.can.manage_users", users)
            .equals("auth.can.manage_projects", projects)
            .equals("auth.can.manage_saved_groups", groups)
            .equals("auth.can.manage_attributes", attributes)
            .equals("auth.can.manage_webhooks", webhooks);
    }

    app.get("/login").await.assert_inertia().equals(
        "auth.can",
        json!({
            "manage_flags": false,
            "manage_environments": false,
            "manage_sdk_connections": false,
            "manage_api_keys": false,
            "manage_users": false,
            "manage_projects": false,
            "manage_saved_groups": false,
            "manage_attributes": false,
            "manage_webhooks": false,
        }),
    );

    Ok(())
}

async fn protect_staging() -> laravel::Result<()> {
    let mut staging = Environment::first_where(Environment::key.eq("staging"))
        .await?
        .expect("staging");
    update!(staging { protected: true }).await?;

    Ok(())
}

/// Every write on one environment of a flag: its switch, its rules, their order and rollouts.
/// The delete comes last, so each succeeds for someone allowed.
fn staging_writes(app: &Application, world: &World) -> Vec<TestRequest> {
    let rule = rule_url(world);

    vec![
        app.put("/flags/checkout/environments/staging")
            .json(json!({ "enabled": true })),
        app.post(RULES).json(new_rule()),
        // Before the rule's update, which saves it without a rollout.
        app.put(format!("{rule}/rollout"))
            .json(json!({ "rollout_percentage": "50" })),
        app.put(format!("{rule}/position")).json(json!({ "direction": "down" })),
        app.put(&rule).json(new_rule()),
        app.delete(&rule),
    ]
}

/// Fails unless every one of `staging_writes` took effect in the flag's draft, and none in the
/// live revision.
async fn assert_staging_drafted(world: &World) -> laravel::Result<()> {
    let draft = revisions::open_draft(&world.flag).await?.expect("a draft");
    let row = draft.flag_environments().first().await?.expect("the draft's row");
    assert!(row.enabled);
    let rules = row.targeting_rules().get().await?;
    assert_eq!(rules.len(), 1);
    assert_ne!(rules[0].origin_id, world.rule.origin_id, "the copied rule was deleted");

    let live = TargetingRule::find_or_fail(world.rule.id).await?;
    assert_eq!(live.rollout_percentage, Some(25));

    Ok(())
}

#[laravel::test]
async fn an_editor_drafts_changes_to_a_protected_environment(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let world = world().await?;
    protect_staging().await?;

    for page in [
        app.get(format!("{RULES}/create")),
        app.get(format!("{}/edit", rule_url(&world))),
    ] {
        page.acting_as(&editor).await.assert_ok();
    }
    for request in staging_writes(&app, &world) {
        request.acting_as(&editor).await.assert_redirect_to("/flags/checkout");
    }

    assert_staging_drafted(&world).await
}

#[laravel::test]
async fn an_editor_still_changes_an_unprotected_environment(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let world = world().await?;
    create!(Environment::factory().protected() { key: "production" }).await?;

    for request in staging_writes(&app, &world) {
        request.acting_as(&editor).await.assert_redirect_to("/flags/checkout");
    }

    assert_staging_drafted(&world).await
}

#[laravel::test]
async fn an_admin_changes_a_protected_environment(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let world = world().await?;
    protect_staging().await?;

    for request in staging_writes(&app, &world) {
        request.acting_as(&admin).await.assert_redirect_to("/flags/checkout");
    }

    assert_staging_drafted(&world).await
}
