use app::models::User;
use app::seeders;
use laravel::model::create;
use laravel::testing::prelude::*;

async fn admin() -> laravel::Result<User> {
    create!(User::factory() {
        email: "admin@example.com",
        password: "correct-horse",
    })
    .await
}

#[laravel::test]
async fn the_sign_in_page_renders(app: Application) {
    app.get("/login")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Auth/Login");
}

#[laravel::test]
async fn an_admin_can_sign_in(app: Application) -> laravel::Result<()> {
    let user = admin().await?;

    app.post("/login")
        .form([("email", "admin@example.com"), ("password", "correct-horse")])
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn the_email_is_not_case_sensitive(app: Application) -> laravel::Result<()> {
    let user = admin().await?;

    app.post("/login")
        .form([("email", "Admin@Example.com"), ("password", "correct-horse")])
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn a_wrong_password_is_rejected(app: Application) -> laravel::Result<()> {
    admin().await?;

    app.post("/login")
        .form([("email", "admin@example.com"), ("password", "wrong-password")])
        .await
        .assert_invalid(&["email"])
        .assert_invalid_messages(&[("email", "These credentials do not match our records.")])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn an_unknown_email_is_rejected(app: Application) -> laravel::Result<()> {
    admin().await?;

    app.post("/login")
        .form([("email", "nobody@example.com"), ("password", "correct-horse")])
        .await
        .assert_invalid(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn remember_me_accepts_the_checkbox_value_inertia_sends(app: Application) -> laravel::Result<()> {
    let user = admin().await?;

    app.post("/login")
        .json(json!({ "email": "admin@example.com", "password": "correct-horse", "remember": "on" }))
        .await
        .assert_authenticated_as(&user)
        .assert_cookie_present("remember_web");

    Ok(())
}

#[laravel::test]
async fn without_remember_me_there_is_no_remember_cookie(app: Application) -> laravel::Result<()> {
    admin().await?;

    app.post("/login")
        .form([("email", "admin@example.com"), ("password", "correct-horse")])
        .await
        .assert_authenticated()
        .assert_cookie_missing("remember_web");

    Ok(())
}

#[laravel::test]
async fn remember_me_signs_the_admin_back_in_after_the_session_ends(app: Application) -> laravel::Result<()> {
    let user = admin().await?;

    let signed_in = app
        .post("/login")
        .form([
            ("email", "admin@example.com"),
            ("password", "correct-horse"),
            ("remember", "on"),
        ])
        .await;

    let remember = signed_in
        .cookie("remember_web")
        .expect("the sign-in sets a remember cookie");

    app.get("/login")
        .cookie("remember_web", &remember)
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn a_signed_in_admin_skips_the_sign_in_page(app: Application) -> laravel::Result<()> {
    let user = admin().await?;

    app.get("/login")
        .acting_as(&user)
        .await
        .assert_redirect_to("/dashboard");

    Ok(())
}

#[laravel::test]
async fn the_seeded_admin_can_sign_in(app: Application) {
    app.seed(seeders::database).await;

    app.post("/login")
        .form([("email", "test@example.com"), ("password", "password")])
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated();
}

async fn fail_to_sign_in(app: &Application, times: usize) {
    for _ in 0..times {
        app.post("/login")
            .form([("email", "admin@example.com"), ("password", "wrong-password")])
            .await
            .assert_invalid_messages(&[("email", "These credentials do not match our records.")]);
    }
}

#[laravel::test]
async fn five_failures_lock_the_sign_in_form(app: Application) -> laravel::Result<()> {
    admin().await?;

    fail_to_sign_in(&app, 5).await;

    app.post("/login")
        .form([("email", "admin@example.com"), ("password", "correct-horse")])
        .await
        .assert_invalid_messages(&[("email", "Too many login attempts. Please try again in")])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn the_lockout_counts_the_email_in_any_case(app: Application) -> laravel::Result<()> {
    admin().await?;

    fail_to_sign_in(&app, 5).await;

    app.post("/login")
        .form([("email", "ADMIN@example.com"), ("password", "correct-horse")])
        .await
        .assert_invalid_messages(&[("email", "Too many login attempts.")])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn a_successful_sign_in_resets_the_failure_count(app: Application) -> laravel::Result<()> {
    let user = admin().await?;

    fail_to_sign_in(&app, 4).await;

    app.post("/login")
        .form([("email", "admin@example.com"), ("password", "correct-horse")])
        .await
        .assert_authenticated_as(&user);

    fail_to_sign_in(&app, 4).await;

    app.post("/login")
        .form([("email", "admin@example.com"), ("password", "correct-horse")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn an_admin_can_sign_out(app: Application) -> laravel::Result<()> {
    let user = admin().await?;

    app.post("/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to("/login")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn a_guest_who_signs_out_is_sent_to_sign_in(app: Application) {
    app.post("/logout").await.assert_redirect_to("/login").assert_guest();
}

#[laravel::test]
async fn signing_out_ends_remember_me(app: Application) -> laravel::Result<()> {
    admin().await?;

    let signed_in = app
        .post("/login")
        .form([
            ("email", "admin@example.com"),
            ("password", "correct-horse"),
            ("remember", "on"),
        ])
        .await;

    let remember = signed_in
        .cookie("remember_web")
        .expect("the sign-in sets a remember cookie");

    app.post("/logout")
        .with_cookies_from(&signed_in)
        .await
        .assert_redirect_to("/login")
        .assert_guest();

    app.get("/login")
        .cookie("remember_web", &remember)
        .await
        .assert_ok()
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn pages_get_the_signed_in_admin(app: Application) -> laravel::Result<()> {
    let user = admin().await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("auth.user.id", user.id)
        .equals("auth.user.name", &user.name)
        .equals("auth.user.email", "admin@example.com")
        .missing("auth.user.password")
        .missing("auth.user.remember_token")
        .missing("auth.user.email_verified_at");

    Ok(())
}

#[laravel::test]
async fn pages_get_no_user_for_a_guest(app: Application) {
    app.get("/login")
        .await
        .assert_inertia()
        .equals("auth.user", json!(null));
}
