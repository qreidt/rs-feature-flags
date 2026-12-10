use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;

use serde_json::json;

use crate::actions::audit;
use crate::models::{Invitation, Role, User, UserPolicy};

#[laravel::input]
#[validate(authorize(UserPolicy::update, route("user")))]
pub struct ChangeRole {
    #[validate(required)]
    pub role: Role,
}

pub async fn index(admin: Authenticated<User>) -> laravel::Result<Page> {
    admin.authorize(UserPolicy::view_any, ()).await?;

    let users = User::query().order_by(User::name.asc()).get().await?;
    let invitations = Invitation::query()
        .filter(Invitation::is_pending())
        .with(Invitation::inviter)
        .order_by(Invitation::expires_at.asc())
        .get()
        .await?;

    Ok(inertia::render("Users/Index", props! { users, invitations }))
}

pub async fn update(
    admin: Authenticated<User>,
    mut user: User,
    Valid(input): Valid<ChangeRole>,
) -> laravel::Result<Redirect> {
    if user.id == admin.id {
        invalid!(role => "You can't change your own role.");
    }

    db::transaction(async |_| {
        if input.role != Role::Admin && user.is_last_admin().await? {
            invalid!(role => "Keep at least one admin.");
        }
        let role = audit::changes().field("role", &user.role, &input.role);
        update!(user { role: input.role }).await?;
        if !role.is_empty() {
            audit::record(&admin, "user.role_changed", &user, role.into_value()).await?;
        }

        Ok(())
    })
    .await?;

    Ok(redirect!(index))
}

/// Deleting the row is what signs them out: the session guard finds no user behind the session or
/// the remember cookie on their next request.
pub async fn destroy(admin: Authenticated<User>, user: User) -> laravel::Result<Redirect> {
    admin.authorize(UserPolicy::delete, &user).await?;

    if user.id == admin.id {
        invalid!(user => "You can't remove yourself.");
    }

    db::transaction(async |_| {
        if user.is_last_admin().await? {
            invalid!(user => "Keep at least one admin.");
        }
        audit::record(&admin, "user.removed", &user, json!({})).await?;
        user.delete().await?;

        Ok(())
    })
    .await?;

    Ok(redirect!(index))
}
