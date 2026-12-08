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
