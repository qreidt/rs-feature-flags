use app::models::{Invitation, Role, User};
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use sha2::{Digest, Sha256};

fn sha256(text: &str) -> String {
    hex::encode(Sha256::digest(text))
}

/// The token is the link's last segment: 40 letters and digits.
fn token_of(link: &str) -> &str {
    let (base, token) = link.rsplit_once("/invitations/").expect("an invitation link");
    assert_eq!(base, laravel::config().app.url.trim_end_matches('/'));
    assert_eq!(token.len(), 40, "{token} isn't 40 characters");
    assert!(
        token.chars().all(|c| c.is_ascii_alphanumeric()),
        "{token} has more than letters and digits"
    );

    token
}

#[laravel::test]
async fn issuing_keeps_only_the_tokens_hash(_app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    let (invitation, link) = Invitation::issue("lia@example.com", Role::Editor, &admin).await?;
    let token = token_of(&link);

    let saved = Invitation::find_or_fail(invitation.id).await?;
    assert_eq!(saved.email, "lia@example.com");
    assert_eq!(saved.role, Role::Editor);
    assert_eq!(saved.invited_by, Some(admin.id));
    assert_eq!(saved.token_hash, sha256(token));
    assert!(saved.accepted_at.is_none());

    let week = laravel::now().plus(7.days());
    assert!(saved.expires_at <= week.timestamp());
    assert!(saved.expires_at > week.minus(1.minutes()).timestamp());

    let json = serde_json::to_string(&saved)?;
    assert!(!json.contains(token) && !json.contains(&saved.token_hash));

    Ok(())
}

#[laravel::test]
async fn every_invitation_gets_its_own_token(_app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    let (_, first) = Invitation::issue("a@example.com", Role::Viewer, &admin).await?;
    let (_, second) = Invitation::issue("b@example.com", Role::Viewer, &admin).await?;

    assert_ne!(token_of(&first), token_of(&second));

    Ok(())
}

#[laravel::test]
async fn find_pending_finds_an_invitation_by_its_token(_app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let (invitation, link) = Invitation::issue("lia@example.com", Role::Editor, &admin).await?;
    let token = token_of(&link).to_owned();

    let found = Invitation::find_pending(&token).await?.expect("the pending invitation");
    assert_eq!(found.id, invitation.id);
    assert!(Invitation::find_pending("x".repeat(40).as_str()).await?.is_none());

    let mut expired = invitation.clone();
    update!(expired {
        expires_at: laravel::now().minus(1.seconds()).timestamp()
    })
    .await?;
    assert!(Invitation::find_pending(&token).await?.is_none());

    let mut accepted = expired;
    update!(accepted {
        expires_at: laravel::now().plus(1.days()).timestamp(),
        accepted_at: laravel::now().timestamp(),
    })
    .await?;
    assert!(Invitation::find_pending(&token).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn the_factory_makes_pending_expired_and_accepted_invitations(_app: Application) -> laravel::Result<()> {
    let pending = Invitation::factory().create().await?;
    let expired = Invitation::factory().expired().create().await?;
    let accepted = Invitation::factory().accepted().create().await?;

    let ids: Vec<u64> = Invitation::query()
        .filter(Invitation::is_pending())
        .get()
        .await?
        .into_iter()
        .map(|invitation| invitation.id)
        .collect();

    assert_eq!(ids, [pending.id]);
    assert_ne!(expired.id, accepted.id);

    Ok(())
}

#[laravel::test]
async fn removing_the_inviter_keeps_the_invitation(_app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let (invitation, _) = Invitation::issue("lia@example.com", Role::Viewer, &admin).await?;

    admin.delete().await?;

    assert_eq!(Invitation::find_or_fail(invitation.id).await?.invited_by, None);

    Ok(())
}

#[laravel::test]
async fn token_hashes_are_unique(_app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let (first, _) = Invitation::issue("lia@example.com", Role::Viewer, &admin).await?;

    let duplicate = create!(Invitation::factory() { token_hash: first.token_hash.clone() }).await;

    assert!(duplicate.is_err());

    Ok(())
}

#[laravel::test]
async fn only_admins_invite_and_revoke(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().create().await?;

    for user in [
        User::factory().viewer().create().await?,
        User::factory().editor().create().await?,
    ] {
        app.get("/invitations/create").acting_as(&user).await.assert_forbidden();
        app.post("/invitations")
            .acting_as(&user)
            .form([("email", "lia@example.com"), ("role", "editor")])
            .await
            .assert_forbidden();
        app.delete(format!("/invitations/{}", invitation.id))
            .acting_as(&user)
            .await
            .assert_forbidden();
    }

    assert_eq!(Invitation::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn the_form_renders_for_an_admin(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    app.get("/invitations/create")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Invitations/Create");

    Ok(())
}

#[laravel::test]
async fn saving_shows_the_link_once(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    let page = app
        .post("/invitations")
        .acting_as(&admin)
        .form([("email", "Lia@Example.com"), ("role", "editor")])
        .follow_redirects()
        .await
        .assert_ok()
        .assert_inertia();

    page.component("Users/Index")
        .flash("issued_invitation.email", "lia@example.com")
        .equals("invitations.0.email", "lia@example.com")
        .missing("invitations.0.token_hash");

    let link = page.page().flash["issued_invitation"]["link"]
        .as_str()
        .expect("the flash has the link")
        .to_owned();
    let found = Invitation::find_pending(token_of(&link))
        .await?
        .expect("the flashed link finds the invitation");
    assert_eq!(found.email, "lia@example.com");
    assert_eq!(found.role, Role::Editor);
    assert_eq!(found.invited_by, Some(admin.id));

    page.reload()
        .await
        .component("Users/Index")
        .missing_flash("issued_invitation");

    Ok(())
}

#[laravel::test]
async fn a_users_email_is_a_field_error(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    create!(User::factory() { email: "ana@example.com" }).await?;

    app.post("/invitations")
        .acting_as(&admin)
        .form([("email", "ANA@example.com"), ("role", "viewer")])
        .await
        .assert_invalid_messages(&[("email", "Someone already uses this email.")]);

    assert_eq!(Invitation::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn a_pending_invitations_email_is_a_field_error(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    create!(Invitation::factory() { email: "lia@example.com" }).await?;
    create!(Invitation::factory().expired() { email: "old@example.com" }).await?;

    app.post("/invitations")
        .acting_as(&admin)
        .form([("email", "lia@example.com"), ("role", "viewer")])
        .await
        .assert_invalid_messages(&[("email", "There's already a pending invitation for this email.")]);

    app.post("/invitations")
        .acting_as(&admin)
        .form([("email", "old@example.com"), ("role", "viewer")])
        .await
        .assert_redirect_to("/users");

    assert_eq!(Invitation::query().count().await?, 3);

    Ok(())
}

#[laravel::test]
async fn bad_input_is_rejected(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    let cases = [
        ([("email", ""), ("role", "viewer")], "email"),
        ([("email", "not an email"), ("role", "viewer")], "email"),
        ([("email", "lia@example.com"), ("role", "owner")], "role"),
    ];

    for (form, field) in cases {
        app.post("/invitations")
            .acting_as(&admin)
            .form(form)
            .await
            .assert_invalid(&[field]);
    }

    assert_eq!(Invitation::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn the_users_page_lists_pending_invitations(app: Application) -> laravel::Result<()> {
    let admin = create!(User::factory() { name: "Test User" }).await?;
    create!(Invitation::factory() {
        email: "later@example.com",
        invited_by: Some(admin.id),
        expires_at: laravel::now().plus(6.days()).timestamp(),
    })
    .await?;
    create!(Invitation::factory() {
        email: "sooner@example.com",
        role: Role::Viewer,
        invited_by: Some(admin.id),
        expires_at: laravel::now().plus(2.days()).timestamp(),
    })
    .await?;
    Invitation::factory().expired().create().await?;
    Invitation::factory().accepted().create().await?;

    app.get("/users")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("invitations", 2)
        .equals("invitations.0.email", "sooner@example.com")
        .equals("invitations.0.role", "viewer")
        .equals("invitations.0.inviter.name", "Test User")
        .equals("invitations.1.email", "later@example.com")
        .missing("invitations.0.token_hash");

    Ok(())
}

#[laravel::test]
async fn revoke_deletes_the_invitation(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let invitation = Invitation::factory().create().await?;

    app.delete(format!("/invitations/{}", invitation.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/users");

    assert!(Invitation::find(invitation.id).await?.is_none());

    Ok(())
}

const NEW_PASSWORD: &str = "correct horse battery";

/// Issues an invitation as an admin would, and returns its link's path.
async fn invite(email: &str, role: Role) -> laravel::Result<String> {
    let admin = User::factory().create().await?;
    let (_, link) = Invitation::issue(email, role, &admin).await?;

    Ok(format!("/invitations/{}", token_of(&link)))
}

#[laravel::test]
async fn a_valid_link_shows_the_form(app: Application) -> laravel::Result<()> {
    let path = invite("lia@example.com", Role::Editor).await?;

    app.get(&path)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Invitations/Accept")
        .equals("email", "lia@example.com")
        .equals("role", "editor");

    Ok(())
}

#[laravel::test]
async fn accepting_creates_the_user_and_signs_them_in(app: Application) -> laravel::Result<()> {
    let path = invite("lia@example.com", Role::Editor).await?;

    let accepted = app
        .post(&path)
        .form([
            ("name", "Lia Martins"),
            ("password", NEW_PASSWORD),
            ("password_confirmation", NEW_PASSWORD),
        ])
        .await;
    accepted.assert_redirect_to("/dashboard");

    let user = User::first_where(User::email.eq("lia@example.com"))
        .await?
        .expect("the invitee has an account");
    assert_eq!(user.name, "Lia Martins");
    assert_eq!(user.role, Role::Editor);
    let invitation = Invitation::first_where(Invitation::email.eq("lia@example.com"))
        .await?
        .expect("the invitation is kept");
    assert!(invitation.accepted_at.is_some());

    app.get("/dashboard")
        .with_cookies_from(&accepted)
        .await
        .assert_inertia()
        .equals("auth.user.email", "lia@example.com")
        .equals("auth.user.role", "editor");

    app.post("/login")
        .form([("email", "lia@example.com"), ("password", NEW_PASSWORD)])
        .await
        .assert_redirect_to("/dashboard");

    Ok(())
}

#[laravel::test]
async fn a_signed_in_user_goes_to_the_dashboard(app: Application) -> laravel::Result<()> {
    let path = invite("lia@example.com", Role::Editor).await?;
    let user = User::factory().viewer().create().await?;

    app.get(&path).acting_as(&user).await.assert_redirect_to("/dashboard");
    app.post(&path)
        .acting_as(&user)
        .form([
            ("name", "Lia Martins"),
            ("password", NEW_PASSWORD),
            ("password_confirmation", NEW_PASSWORD),
        ])
        .await
        .assert_redirect_to("/dashboard");

    assert!(User::first_where(User::email.eq("lia@example.com")).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn the_invite_form_still_needs_a_signed_in_admin(app: Application) -> laravel::Result<()> {
    app.get("/invitations/create").await.assert_redirect_to("/login");

    Ok(())
}

const NO_LONGER_VALID: &str = "This invitation link is no longer valid. Ask an admin for a new one.";

fn new_account() -> [(&'static str, &'static str); 3] {
    [
        ("name", "Lia Martins"),
        ("password", NEW_PASSWORD),
        ("password_confirmation", NEW_PASSWORD),
    ]
}

/// The page and the form answer a dead link with the same 404.
async fn assert_no_longer_valid(app: &Application, path: &str) {
    for response in [app.get(path).await, app.post(path).form(new_account()).await] {
        response
            .assert_not_found()
            .assert_inertia()
            .component("Error")
            .equals("error.message", NO_LONGER_VALID);
    }
}

#[laravel::test]
async fn a_used_link_is_no_longer_valid(app: Application) -> laravel::Result<()> {
    let path = invite("lia@example.com", Role::Editor).await?;
    app.post(&path)
        .form(new_account())
        .await
        .assert_redirect_to("/dashboard");

    assert_no_longer_valid(&app, &path).await;
    let accounts = User::query().filter(User::email.eq("lia@example.com")).count().await?;
    assert_eq!(accounts, 1);

    Ok(())
}

#[laravel::test]
async fn expired_revoked_and_unknown_links_are_no_longer_valid(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    let (mut expired, expired_link) = Invitation::issue("expired@example.com", Role::Editor, &admin).await?;
    update!(expired {
        expires_at: laravel::now().minus(1.minutes()).timestamp(),
    })
    .await?;
    let (revoked, revoked_link) = Invitation::issue("revoked@example.com", Role::Editor, &admin).await?;
    revoked.delete().await?;

    for link in [expired_link, revoked_link] {
        assert_no_longer_valid(&app, &format!("/invitations/{}", token_of(&link))).await;
    }
    assert_no_longer_valid(&app, "/invitations/notatokenanyoneissuedforthisappatall0").await;

    assert_eq!(User::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn bad_input_creates_nothing(app: Application) -> laravel::Result<()> {
    let path = invite("lia@example.com", Role::Editor).await?;
    let token = path.trim_start_matches("/invitations/");

    app.post(&path)
        .form([
            ("name", "Lia Martins"),
            ("password", "elevenchars"),
            ("password_confirmation", "elevenchars"),
        ])
        .await
        .assert_invalid_messages(&[("password", "Use at least 12 characters.")]);
    app.post(&path)
        .form([
            ("name", "Lia Martins"),
            ("password", NEW_PASSWORD),
            ("password_confirmation", "correct horse battery staple"),
        ])
        .await
        .assert_invalid_messages(&[("password", "The passwords don't match.")]);
    app.post(&path)
        .form([("password", NEW_PASSWORD), ("password_confirmation", NEW_PASSWORD)])
        .await
        .assert_invalid(&["name"]);

    assert!(User::first_where(User::email.eq("lia@example.com")).await?.is_none());
    assert!(Invitation::find_pending(token).await?.is_some());

    Ok(())
}
