use app::models::{Role, User};
use app::seeders;
use laravel::db;
use laravel::model::{create, update};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn a_user_created_without_a_role_is_a_viewer(_app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "New Person",
        email: "new@example.com",
        password: "password",
    })
    .await?;

    assert_eq!(user.role, Role::Viewer);
    assert_eq!(User::find_or_fail(user.id).await?.role, Role::Viewer);

    Ok(())
}

#[laravel::test]
async fn the_factory_makes_admins_editors_and_viewers(_app: Application) -> laravel::Result<()> {
    assert_eq!(User::factory().create().await?.role, Role::Admin);
    assert_eq!(User::factory().editor().create().await?.role, Role::Editor);
    assert_eq!(User::factory().viewer().create().await?.role, Role::Viewer);

    Ok(())
}

#[laravel::test]
async fn every_role_saves_and_loads(_app: Application) -> laravel::Result<()> {
    let mut user = User::factory().create().await?;

    for role in [Role::Viewer, Role::Editor, Role::Admin] {
        update!(user { role }).await?;

        assert_eq!(User::find_or_fail(user.id).await?.role, role);
    }

    Ok(())
}

#[laravel::test]
async fn a_role_the_app_does_not_know_fails_to_load(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let id = user.id as i64;

    db::query!("UPDATE users SET role = 'owner' WHERE id = {id}")
        .update()
        .await?;

    assert!(User::find(user.id).await.is_err());

    Ok(())
}

#[laravel::test]
async fn roles_decide_who_edits_and_who_administers(_app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let editor = User::factory().editor().create().await?;
    let viewer = User::factory().viewer().create().await?;

    assert!(admin.can_edit() && admin.is_admin());
    assert!(editor.can_edit() && !editor.is_admin());
    assert!(!viewer.can_edit() && !viewer.is_admin());

    Ok(())
}

#[laravel::test]
async fn pages_get_the_users_role(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;

    app.get("/dashboard")
        .acting_as(&editor)
        .await
        .assert_inertia()
        .equals("auth.user.role", "editor");

    Ok(())
}

#[laravel::test]
async fn the_seeder_adds_one_user_per_role(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    let role_of = async |email: &str| -> laravel::Result<Role> {
        Ok(User::first_where(User::email.eq(email)).await?.expect(email).role)
    };

    assert_eq!(role_of("test@example.com").await?, Role::Admin);
    assert_eq!(role_of("editor@example.com").await?, Role::Editor);
    assert_eq!(role_of("viewer@example.com").await?, Role::Viewer);

    Ok(())
}

/// Signs in through the form, so later requests carry a real session and remember cookie.
async fn sign_in(app: &Application, user: &User) -> TestResponse {
    let response = app
        .post("/login")
        .form([
            ("email", user.email.as_str()),
            ("password", "password"),
            ("remember", "on"),
        ])
        .await;
    response.assert_redirect_to("/dashboard");

    response
}

#[laravel::test]
async fn only_admins_reach_the_users_page_and_its_writes(app: Application) -> laravel::Result<()> {
    let other = User::factory().viewer().create().await?;

    app.get("/users").await.assert_redirect_to("/login");

    for user in [
        User::factory().viewer().create().await?,
        User::factory().editor().create().await?,
    ] {
        app.get("/users").acting_as(&user).await.assert_forbidden();
        app.put(format!("/users/{}", other.id))
            .acting_as(&user)
            .json(json!({ "role": "admin" }))
            .await
            .assert_forbidden();
        app.delete(format!("/users/{}", other.id))
            .acting_as(&user)
            .await
            .assert_forbidden();
    }

    assert_eq!(User::find_or_fail(other.id).await?.role, Role::Viewer);

    Ok(())
}

#[laravel::test]
async fn users_are_listed_by_name(app: Application) -> laravel::Result<()> {
    let admin = create!(User::factory() { name: "Mia Costa" }).await?;
    create!(User::factory().viewer() { name: "Zoe Lima" }).await?;
    create!(User::factory().editor() { name: "Ana Souza" }).await?;

    app.get("/users")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Users/Index")
        .equals("users.0.name", "Ana Souza")
        .equals("users.1.name", "Mia Costa")
        .equals("users.2.name", "Zoe Lima")
        .equals("users.0.role", "editor")
        .missing("users.0.password");

    Ok(())
}

#[laravel::test]
async fn an_admin_changes_a_role_and_the_users_next_page_has_it(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let viewer = User::factory().viewer().create().await?;
    let session = sign_in(&app, &viewer).await;

    app.put(format!("/users/{}", viewer.id))
        .acting_as(&admin)
        .json(json!({ "role": "editor" }))
        .await
        .assert_redirect_to("/users");

    assert_eq!(User::find_or_fail(viewer.id).await?.role, Role::Editor);
    app.get("/dashboard")
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .equals("auth.user.role", "editor")
        .equals("auth.can.manage_flags", true);

    Ok(())
}

#[laravel::test]
async fn a_role_must_be_one_of_the_three(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let viewer = User::factory().viewer().create().await?;

    app.put(format!("/users/{}", viewer.id))
        .acting_as(&admin)
        .json(json!({ "role": "owner" }))
        .await
        .assert_invalid(&["role"]);

    assert_eq!(User::find_or_fail(viewer.id).await?.role, Role::Viewer);

    Ok(())
}

#[laravel::test]
async fn you_cannot_change_your_own_role(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    User::factory().create().await?;

    app.put(format!("/users/{}", admin.id))
        .acting_as(&admin)
        .json(json!({ "role": "viewer" }))
        .await
        .assert_invalid_messages(&[("role", "You can't change your own role.")]);

    assert_eq!(User::find_or_fail(admin.id).await?.role, Role::Admin);

    Ok(())
}

#[laravel::test]
async fn you_cannot_remove_yourself(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    User::factory().create().await?;

    app.delete(format!("/users/{}", admin.id))
        .acting_as(&admin)
        .json(json!({}))
        .await
        .assert_invalid_messages(&[("user", "You can't remove yourself.")]);

    assert!(User::find(admin.id).await?.is_some());

    Ok(())
}

#[laravel::test]
async fn the_last_admin_is_the_one_no_other_admin_backs_up(_app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let editor = User::factory().editor().create().await?;

    assert!(admin.is_last_admin().await?);
    assert!(!editor.is_last_admin().await?);

    let second = User::factory().create().await?;

    assert!(!admin.is_last_admin().await?);
    assert!(!second.is_last_admin().await?);

    Ok(())
}

#[laravel::test]
async fn an_admin_removes_a_user(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let editor = User::factory().editor().create().await?;

    app.delete(format!("/users/{}", editor.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/users");

    assert!(User::find(editor.id).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn a_removed_user_is_signed_out_on_their_next_request(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let editor = User::factory().editor().create().await?;
    let session = sign_in(&app, &editor).await;

    app.get("/dashboard").with_cookies_from(&session).await.assert_ok();

    app.delete(format!("/users/{}", editor.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/users");

    app.get("/dashboard")
        .with_cookies_from(&session)
        .await
        .assert_redirect_to("/login");

    Ok(())
}
