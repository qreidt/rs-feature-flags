use app::models::{
    ApiKey, AuditEvent, Environment, Flag, FlagEnvironment, Invitation, Project, SdkConnection, TargetingRule, User,
};
use laravel::model::create;
use laravel::testing::TestRequest;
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

#[laravel::test]
async fn environments_connections_and_projects_are_recorded(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let as_admin = |request: TestRequest| request.acting_as(&admin);

    as_admin(
        app.post("/environments")
            .json(json!({ "key": "qa", "description": "QA builds." })),
    )
    .await
    .assert_redirect();
    as_admin(
        app.put("/environments/qa")
            .json(json!({ "description": "QA builds.", "protected": true })),
    )
    .await
    .assert_redirect();
    let qa = Environment::query()
        .filter(Environment::key.eq("qa"))
        .first_or_fail()
        .await?;
    as_admin(
        app.post("/projects")
            .json(json!({ "key": "checkout", "name": "Checkout" })),
    )
    .await
    .assert_redirect();
    as_admin(app.put("/projects/checkout").json(json!({ "name": "Checkout flow" })))
        .await
        .assert_redirect();
    as_admin(
        app.post("/sdk-connections")
            .json(json!({ "name": "Web app", "environment_id": qa.id })),
    )
    .await
    .assert_redirect();
    let connection = SdkConnection::query().first_or_fail().await?;
    let url = format!("/sdk-connections/{}", connection.id);
    as_admin(app.put(&url).json(json!({ "name": "Web" })))
        .await
        .assert_redirect();
    as_admin(app.delete(&url)).await.assert_redirect();
    as_admin(app.delete("/projects/checkout")).await.assert_redirect();
    as_admin(app.delete("/environments/qa")).await.assert_redirect();

    let recorded: Vec<_> = events()
        .await?
        .into_iter()
        .map(|event| (event.action, event.subject_label, event.details))
        .collect();
    assert_eq!(
        recorded,
        [
            ("environment.created".to_owned(), "qa".to_owned(), json!({})),
            (
                "environment.updated".to_owned(),
                "qa".to_owned(),
                json!({ "protected": { "from": false, "to": true } })
            ),
            ("project.created".to_owned(), "checkout".to_owned(), json!({})),
            (
                "project.updated".to_owned(),
                "checkout".to_owned(),
                json!({ "name": { "from": "Checkout", "to": "Checkout flow" } })
            ),
            (
                "sdk_connection.created".to_owned(),
                "Web app".to_owned(),
                json!({ "environment": "qa", "project": null })
            ),
            (
                "sdk_connection.updated".to_owned(),
                "Web".to_owned(),
                json!({ "name": { "from": "Web app", "to": "Web" } })
            ),
            ("sdk_connection.deleted".to_owned(), "Web".to_owned(), json!({})),
            ("project.deleted".to_owned(), "checkout".to_owned(), json!({})),
            ("environment.deleted".to_owned(), "qa".to_owned(), json!({})),
        ]
    );

    Ok(())
}

#[laravel::test]
async fn api_keys_are_recorded_without_their_secret(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let production = create!(Environment::factory() { key: "production" }).await?;

    let page = app
        .post("/api-keys")
        .acting_as(&admin)
        .json(json!({ "name": "Checkout service", "environment_id": production.id }))
        .follow_redirects()
        .await
        .assert_inertia();
    let secret = page.page().flash["issued_key"]["secret"]
        .as_str()
        .expect("the secret is flashed once")
        .to_owned();
    let key = ApiKey::query().first_or_fail().await?;
    app.delete(format!("/api-keys/{}", key.id))
        .acting_as(&admin)
        .await
        .assert_redirect();

    let events = events().await?;
    assert_eq!(
        events.iter().map(|event| event.action.as_str()).collect::<Vec<_>>(),
        ["api_key.created", "api_key.deleted"]
    );
    assert_eq!(
        events[0].details,
        json!({ "environment": "production", "project": null })
    );
    assert_eq!(events[0].subject_label, "Checkout service");
    for event in &events {
        let text = event.details.to_string();
        assert!(!text.contains(&secret), "{text} holds the secret");
    }

    Ok(())
}

#[laravel::test]
async fn role_changes_and_removals_are_recorded(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let bruno = create!(User::factory().viewer() { name: "Bruno Lima" }).await?;
    let url = format!("/users/{}", bruno.id);

    app.put(&url)
        .acting_as(&admin)
        .json(json!({ "role": "editor" }))
        .await
        .assert_redirect();
    app.delete(&url).acting_as(&admin).await.assert_redirect();

    let events = events().await?;
    assert_eq!(events.len(), 2);
    assert_eq!(events[0].action, "user.role_changed");
    assert_eq!(
        events[0].details,
        json!({ "role": { "from": "viewer", "to": "editor" } })
    );
    assert_eq!(events[1].action, "user.removed");
    for event in &events {
        assert_eq!(
            (
                event.subject_type.as_str(),
                event.subject_id,
                event.subject_label.as_str()
            ),
            ("user", bruno.id, "Bruno Lima")
        );
    }

    Ok(())
}

#[laravel::test]
async fn invitations_are_recorded_without_their_token(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let password = "correct horse battery";

    let page = app
        .post("/invitations")
        .acting_as(&admin)
        .json(json!({ "email": "lia@example.com", "role": "editor" }))
        .follow_redirects()
        .await
        .assert_inertia();
    let link = page.page().flash["issued_invitation"]["link"]
        .as_str()
        .expect("the link is flashed once")
        .to_owned();
    let token = link
        .rsplit_once("/invitations/")
        .expect("an invitation link")
        .1
        .to_owned();
    app.post(format!("/invitations/{token}"))
        .form([
            ("name", "Lia Martins"),
            ("password", password),
            ("password_confirmation", password),
        ])
        .await
        .assert_redirect_to("/dashboard");

    app.post("/invitations")
        .acting_as(&admin)
        .json(json!({ "email": "rui@example.com", "role": "viewer" }))
        .await
        .assert_redirect();
    let revoked = Invitation::query()
        .filter(Invitation::email.eq("rui@example.com"))
        .first_or_fail()
        .await?;
    app.delete(format!("/invitations/{}", revoked.id))
        .acting_as(&admin)
        .await
        .assert_redirect();

    let lia = User::query()
        .filter(User::email.eq("lia@example.com"))
        .first_or_fail()
        .await?;
    let recorded: Vec<_> = events()
        .await?
        .into_iter()
        .map(|event| (event.action, event.user_id, event.subject_label, event.details))
        .collect();
    assert_eq!(
        recorded,
        [
            (
                "invitation.created".to_owned(),
                Some(admin.id),
                "lia@example.com".to_owned(),
                json!({ "role": "editor" })
            ),
            (
                "invitation.accepted".to_owned(),
                Some(lia.id),
                "lia@example.com".to_owned(),
                json!({ "role": "editor" })
            ),
            (
                "invitation.created".to_owned(),
                Some(admin.id),
                "rui@example.com".to_owned(),
                json!({ "role": "viewer" })
            ),
            (
                "invitation.revoked".to_owned(),
                Some(admin.id),
                "rui@example.com".to_owned(),
                json!({})
            ),
        ]
    );
    for event in events().await? {
        let text = event.details.to_string();
        assert!(
            !text.contains(&token) && !text.contains(password),
            "{text} holds a secret"
        );
    }

    Ok(())
}
