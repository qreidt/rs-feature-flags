use app::models::{AuditEvent, Environment, Flag, FlagEnvironment, Project, TargetingRule, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

async fn events() -> laravel::Result<Vec<AuditEvent>> {
    AuditEvent::query().order_by(AuditEvent::id.asc()).get().await
}

async fn actions() -> laravel::Result<Vec<String>> {
    Ok(events().await?.into_iter().map(|event| event.action).collect())
}

async fn last() -> laravel::Result<AuditEvent> {
    AuditEvent::query()
        .order_by(AuditEvent::id.desc())
        .first_or_fail()
        .await
}

/// `checkout-redesign`, live and on in `production` with one rule; `staging` with no row.
async fn checkout() -> laravel::Result<Flag> {
    let flag = create!(Flag::factory() { key: "checkout-redesign" }).await?;
    let production = create!(Environment::factory() { key: "production" }).await?;
    create!(Environment::factory() { key: "staging" }).await?;
    let row = create!(FlagEnvironment::factory() { flag: &flag, environment: &production }).await?;
    create!(TargetingRule::factory() { flag_environment: &row }).await?;

    Flag::find_or_fail(flag.id).await
}

#[laravel::test]
async fn creating_editing_and_deleting_a_flag_are_recorded(app: Application) -> laravel::Result<()> {
    let editor = create!(User::factory().editor() { name: "Ana Souza" }).await?;
    let project = create!(Project::factory() { key: "checkout" }).await?;

    app.post("/flags")
        .acting_as(&editor)
        .json(json!({ "key": "new-checkout", "value_type": "boolean", "default_value": "true" }))
        .await
        .assert_redirect();
    let flag = Flag::query()
        .filter(Flag::key.eq("new-checkout"))
        .first_or_fail()
        .await?;

    let created = last().await?;
    assert_eq!(created.action, "flag.created");
    assert_eq!(created.user_id, Some(editor.id));
    assert_eq!(created.user_name, "Ana Souza");
    assert_eq!(
        (
            created.subject_type.as_str(),
            created.subject_id,
            created.subject_label.as_str()
        ),
        ("flag", flag.id, "new-checkout")
    );
    assert_eq!(
        created.details,
        json!({ "value_type": "boolean", "default_value": true })
    );

    app.put("/flags/new-checkout")
        .acting_as(&editor)
        .json(json!({ "description": "The new flow.", "default_value": "true", "project_id": project.id }))
        .await
        .assert_redirect();
    let updated = last().await?;
    assert_eq!(updated.action, "flag.updated");
    assert_eq!(
        updated.details,
        json!({
            "description": { "from": null, "to": "The new flow." },
            "project_id": { "from": null, "to": project.id },
        })
    );

    app.delete("/flags/new-checkout")
        .acting_as(&editor)
        .await
        .assert_redirect();
    let deleted = last().await?;
    assert_eq!(deleted.action, "flag.deleted");
    assert_eq!(
        (deleted.subject_id, deleted.subject_label.as_str()),
        (flag.id, "new-checkout")
    );

    assert_eq!(actions().await?, ["flag.created", "flag.updated", "flag.deleted"]);

    Ok(())
}

#[laravel::test]
async fn a_new_default_value_records_the_draft_it_opens_not_a_flag_update(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let flag = checkout().await?;

    app.put("/flags/checkout-redesign")
        .acting_as(&editor)
        .json(json!({ "description": flag.description, "default_value": "true" }))
        .await
        .assert_redirect();

    assert_eq!(actions().await?, ["revision.opened"]);
    assert_eq!(last().await?.details, json!({ "number": 2 }));

    Ok(())
}

#[laravel::test]
async fn a_drafts_life_is_recorded(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let admin = User::factory().create().await?;
    let flag = checkout().await?;
    let toggle = |enabled: bool| {
        app.put("/flags/checkout-redesign/environments/staging")
            .json(json!({ "enabled": enabled }))
    };

    toggle(true).acting_as(&editor).await.assert_redirect();
    toggle(true).acting_as(&admin).await.assert_redirect();
    app.post("/flags/checkout-redesign/revisions/2/publications")
        .acting_as(&admin)
        .json(json!({ "comment": "Turn on in staging" }))
        .await
        .assert_redirect();
    app.post("/flags/checkout-redesign/revisions/1/restorations")
        .acting_as(&editor)
        .await
        .assert_redirect();
    app.delete("/flags/checkout-redesign/revisions/3")
        .acting_as(&editor)
        .await
        .assert_redirect();

    let events = events().await?;
    let recorded: Vec<_> = events
        .iter()
        .map(|event| (event.action.as_str(), event.user_id, event.details.clone()))
        .collect();
    assert_eq!(
        recorded,
        [
            ("revision.opened", Some(editor.id), json!({ "number": 2 })),
            (
                "revision.published",
                Some(admin.id),
                json!({ "number": 2, "comment": "Turn on in staging", "summary": "staging: switched on" })
            ),
            (
                "revision.restored",
                Some(editor.id),
                json!({ "number": 3, "restored": 1 })
            ),
            ("revision.discarded", Some(editor.id), json!({ "number": 3 })),
        ]
    );
    for event in &events {
        assert_eq!(
            (
                event.subject_type.as_str(),
                event.subject_id,
                event.subject_label.as_str()
            ),
            ("flag", flag.id, "checkout-redesign")
        );
    }

    Ok(())
}

#[laravel::test]
async fn a_denied_or_failed_write_records_nothing(app: Application) -> laravel::Result<()> {
    let viewer = User::factory().viewer().create().await?;
    let editor = User::factory().editor().create().await?;
    checkout().await?;

    app.post("/flags")
        .acting_as(&viewer)
        .json(json!({ "key": "nope", "value_type": "boolean", "default_value": "true" }))
        .await
        .assert_forbidden();
    app.post("/flags")
        .acting_as(&editor)
        .json(json!({ "key": "Not A Key", "value_type": "boolean", "default_value": "true" }))
        .await
        .assert_invalid(&["key"]);
    app.put(format!("/flags/checkout-redesign/environments/staging/rules/{}", 9_999))
        .acting_as(&editor)
        .json(json!({ "conditions": [], "value": "true" }))
        .await
        .assert_not_found();

    assert!(events().await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn a_removed_users_events_keep_their_name(app: Application) -> laravel::Result<()> {
    let editor = create!(User::factory().editor() { name: "Ana Souza" }).await?;
    checkout().await?;
    app.put("/flags/checkout-redesign/environments/staging")
        .acting_as(&editor)
        .json(json!({ "enabled": true }))
        .await
        .assert_redirect();

    editor.delete().await?;

    let event = last().await?;
    assert_eq!(event.user_id, None);
    assert_eq!(event.user_name, "Ana Souza");
    assert_ne!(event.details, Value::Null);

    Ok(())
}
