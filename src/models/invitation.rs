use laravel::auth::policy;
use laravel::db::Condition;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::str;
use laravel::time::Timestamp;
use sha2::{Digest, Sha256};

use crate::models::{Role, User};

/// A link that lets one person create an account with a role. The table keeps only the token's
/// hash: the link exists once, when it's issued.
#[model]
pub struct Invitation {
    pub id: u64,
    pub email: String,
    pub role: Role,
    #[serde(skip)]
    pub token_hash: String,
    pub invited_by: Option<u64>,
    pub expires_at: Timestamp,
    pub accepted_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "invited_by")]
    pub inviter: BelongsTo<Option<User>>,
}

impl Invitation {
    /// Creates an invitation and returns it with its link, which nothing stores.
    pub async fn issue(email: &str, role: Role, inviter: &User) -> laravel::Result<(Self, String)> {
        let token = str::random(40);

        let invitation = create!(Invitation {
            email,
            role,
            token_hash: hash(&token),
            invited_by: Some(inviter.id),
            expires_at: laravel::now().plus(7.days()).timestamp(),
        })
        .await?;

        // The admin pastes the link elsewhere, so it names the public address.
        let config = laravel::config();
        let app_url = config.app.url.trim_end_matches('/');

        Ok((invitation, format!("{app_url}/invitations/{token}")))
    }

    /// Not accepted yet, and not expired.
    pub fn is_pending() -> Condition {
        Invitation::accepted_at.is_null() & Invitation::expires_at.gt(laravel::now().timestamp())
    }

    /// Locks the row, so inside a transaction a second accept of the same link waits for the
    /// first, then finds it accepted.
    pub async fn find_pending(token: &str) -> laravel::Result<Option<Self>> {
        Invitation::query()
            .filter(Invitation::token_hash.eq(hash(token)) & Invitation::is_pending())
            .lock_for_update()
            .first()
            .await
    }
}

/// Only admins invite people and revoke invitations.
pub struct InvitationPolicy;

#[policy]
impl InvitationPolicy {
    pub fn create(user: &User) -> bool {
        user.is_admin()
    }

    pub fn delete(user: &User, _invitation: &Invitation) -> bool {
        user.is_admin()
    }
}

fn hash(token: &str) -> String {
    hex::encode(Sha256::digest(token))
}

#[factory(Invitation)]
pub struct InvitationFactory;

impl InvitationFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Invitation> {
        create!(Invitation {
            email: fake.unique().email(),
            role: Role::Editor,
            token_hash: hash(&str::random(40)),
            expires_at: laravel::now().plus(7.days()).timestamp(),
        })
    }

    pub fn expired(self) -> Self {
        self.state(|invitation, _| invitation.expires_at(laravel::now().minus(1.days()).timestamp()))
    }

    pub fn accepted(self) -> Self {
        self.state(|invitation, _| invitation.accepted_at(laravel::now().timestamp()))
    }
}
