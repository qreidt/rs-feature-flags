use app::models::{Role, User};
use app::seeders;
use laravel::db;
use laravel::model::{create, update};
use laravel::testing::prelude::*;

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
