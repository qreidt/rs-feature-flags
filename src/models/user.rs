use laravel::auth::{Authenticatable, RememberToken, policy};
use laravel::hash::PasswordHash;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    /// `viewer` when a row is inserted without one, so a new account changes nothing until an
    /// admin says so.
    #[default]
    pub role: Role,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Viewer,
    Editor,
    Admin,
}

impl User {
    pub fn can_edit(&self) -> bool {
        matches!(self.role, Role::Editor | Role::Admin)
    }

    pub fn is_admin(&self) -> bool {
        self.role == Role::Admin
    }

    /// Whether this user is the only admin, read from the database rather than this copy. It locks
    /// the admins' rows, so two admins demoting or removing each other at once can't both pass:
    /// call it in the transaction that makes the change.
    pub async fn is_last_admin(&self) -> laravel::Result<bool> {
        let admins = User::query()
            .filter(User::role.eq(Role::Admin))
            .lock_for_update()
            .pluck(User::id)
            .await?;

        Ok(admins == [self.id])
    }
}

/// Only admins see who has access, change a role or remove someone.
pub struct UserPolicy;

#[policy]
impl UserPolicy {
    pub fn view_any(user: &User) -> bool {
        user.is_admin()
    }

    pub fn update(user: &User, _other: &User) -> bool {
        user.is_admin()
    }

    pub fn delete(user: &User, _other: &User) -> bool {
        user.is_admin()
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    /// Admins by default, so tests that sign in and change things don't each pick a role.
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
            role: Role::Admin,
        })
    }

    pub fn editor(self) -> Self {
        self.state(|user, _| user.role(Role::Editor))
    }

    pub fn viewer(self) -> Self {
        self.state(|user, _| user.role(Role::Viewer))
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }
}
