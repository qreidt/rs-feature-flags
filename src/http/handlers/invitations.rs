use laravel::db;
use laravel::inertia::{self, Page};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::invalid;
use serde::Serialize;
use serde_json::json;

use crate::actions::audit;
use crate::http::handlers::users;
use crate::models::{Invitation, InvitationPolicy, Role, User};

/// No `fills`: `Invitation::issue` makes the row, with a token the form never sees.
#[laravel::input]
#[validate(authorize(InvitationPolicy::create))]
pub struct NewInvitation {
    #[validate(bail, required, email, max_length(255))]
    pub email: String,
    #[validate(required)]
    pub role: Role,
}

/// Flashed to the users page once, right after saving: the only time the link leaves the server.
#[derive(Serialize)]
struct IssuedInvitation {
    email: String,
    link: String,
    expires_at: Timestamp,
}

pub async fn create(admin: Authenticated<User>) -> laravel::Result<Page> {
    admin.authorize(InvitationPolicy::create, ()).await?;

    Ok(inertia::render("Invitations/Create", ()))
}

pub async fn store(admin: Authenticated<User>, Valid(input): Valid<NewInvitation>) -> laravel::Result<Redirect> {
    // Sign-in lowercases emails too, so `Ana@example.com` is the same person as `ana@example.com`.
    let email = input.email.trim().to_lowercase();

    let (invitation, link) = db::transaction(async |tx| {
        // Nothing in the table stops a second invitation, so requests for one email take turns.
        db::query!(tx, "SELECT pg_advisory_xact_lock(hashtext({email}))")
            .statement()
            .await?;

        if User::query().filter(User::email.eq(&email)).exists().await? {
            invalid!(email => "Someone already uses this email.");
        }
        let pending = Invitation::email.eq(&email) & Invitation::is_pending();
        if Invitation::query().filter(pending).exists().await? {
            invalid!(email => "There's already a pending invitation for this email.");
        }

        let (invitation, link) = Invitation::issue(&email, input.role, &admin).await?;
        // The link carries the token, so only the role is recorded.
        audit::record(
            &admin,
            "invitation.created",
            &invitation,
            json!({ "role": invitation.role }),
        )
        .await?;

        Ok((invitation, link))
    })
    .await?;

    inertia::flash(
        "issued_invitation",
        IssuedInvitation {
            email: invitation.email,
            link,
            expires_at: invitation.expires_at,
        },
    )?;

    Ok(redirect!(users::index))
}

pub async fn destroy(admin: Authenticated<User>, invitation: Invitation) -> laravel::Result<Redirect> {
    admin.authorize(InvitationPolicy::delete, &invitation).await?;

    db::transaction(async |_| {
        audit::record(&admin, "invitation.revoked", &invitation, json!({})).await?;
        invitation.delete().await
    })
    .await?;

    Ok(redirect!(users::index))
}
