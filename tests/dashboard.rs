use app::models::User;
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
async fn a_guest_is_sent_from_home_to_sign_in(app: Application) {
    app.get("/").await.assert_redirect_to("/login").assert_guest();
}

#[laravel::test]
async fn a_guest_is_sent_from_the_dashboard_to_sign_in(app: Application) {
    app.get("/dashboard").await.assert_redirect_to("/login").assert_guest();
}

#[laravel::test]
async fn home_goes_to_the_dashboard(app: Application) -> laravel::Result<()> {
    let user = admin().await?;

    app.get("/").acting_as(&user).await.assert_redirect_to("/dashboard");

    Ok(())
}

#[laravel::test]
async fn the_dashboard_renders(app: Application) -> laravel::Result<()> {
    let user = admin().await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dashboard");

    Ok(())
}

#[laravel::test]
async fn pages_encrypt_their_history(app: Application) -> laravel::Result<()> {
    let user = admin().await?;

    let dashboard = app.get("/dashboard").acting_as(&user).await;

    assert!(dashboard.assert_inertia().page().encrypt_history);

    Ok(())
}

#[laravel::test]
async fn signing_out_clears_the_history(app: Application) -> laravel::Result<()> {
    let user = admin().await?;

    let before = app.get("/login").await;
    assert!(!before.assert_inertia().page().clear_history);

    let signed_out = app.post("/logout").acting_as(&user).await;
    signed_out.assert_redirect_to("/login");

    let after = app.get("/login").with_cookies_from(&signed_out).await;
    assert!(after.assert_inertia().page().clear_history);

    Ok(())
}

#[laravel::test]
async fn signing_in_returns_to_the_page_asked_for(app: Application) -> laravel::Result<()> {
    let user = admin().await?;

    let visit = app.get("/").await;
    visit.assert_redirect_to("/login");

    app.post("/login")
        .with_cookies_from(&visit)
        .form([("email", "admin@example.com"), ("password", "correct-horse")])
        .await
        .assert_redirect_to("/")
        .assert_authenticated_as(&user);

    Ok(())
}
