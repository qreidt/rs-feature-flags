use laravel::auth::Auth;
use laravel::db;
use laravel::errors::Status;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use serde_json::json;

use crate::actions::audit;
use crate::http::handlers::dashboard;
use crate::models::{Invitation, User};

/// Unknown, expired, revoked and used links all end here: the invitee can't tell them apart,
/// and the fix is the same. `app.rs` renders it on the `Error` page with its message.
#[derive(Debug, thiserror::Error, Status)]
#[error("This invitation link is no longer valid. Ask an admin for a new one.")]
#[status(404)]
pub struct NoLongerValid;

#[laravel::input]
#[validate(anyone)]
pub struct NewAccount {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(
        required,
        password(min = 12).message("Use at least 12 characters."),
        confirmed.message("The passwords don't match."),
    )]
    password: Password,
}

pub async fn create(Params(token): Params<String>) -> laravel::Result<Page> {
    let invitation = pending(&token).await?;

    Ok(inertia::render(
        "Invitations/Accept",
        props! {
            "email" => invitation.email,
            "role" => invitation.role,
        },
    ))
}

pub async fn store(
    auth: Auth<User>,
    Params(token): Params<String>,
    Valid(account): Valid<NewAccount>,
) -> laravel::Result<Redirect> {
    let user = db::transaction(async |_| {
        let mut invitation = pending(&token).await?;

        let user = create!(User {
            name: &account.name,
            email: &invitation.email,
            password: &account.password,
            role: invitation.role,
        })
        .await?;
        update!(invitation {
            accepted_at: Some(laravel::now().timestamp())
        })
        .await?;
        // The new user is the one acting: nobody else is signed in.
        audit::record(
            &user,
            "invitation.accepted",
            &invitation,
            json!({ "role": invitation.role }),
        )
        .await?;

        Ok(user)
    })
    .await?;

    // After the commit, so a rolled-back accept never leaves a session behind.
    auth.login(&user).await?;

    Ok(redirect!(dashboard::show))
}

async fn pending(token: &str) -> laravel::Result<Invitation> {
    Ok(Invitation::find_pending(token).await?.ok_or(NoLongerValid)?)
}
