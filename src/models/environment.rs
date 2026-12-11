use laravel::auth::policy;
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{SdkConnection, User};

#[model(route_key = "key")]
pub struct Environment {
    pub id: u64,
    pub key: String,
    pub description: Option<String>,
    /// Only admins change a flag's switch, rules, order or rollouts here.
    #[default]
    pub protected: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub sdk_connections: HasMany<SdkConnection>,
}

/// Only admins add, change or remove environments: each one changes what every app reads.
pub struct EnvironmentPolicy;

#[policy]
impl EnvironmentPolicy {
    pub fn create(user: &User) -> bool {
        user.is_admin()
    }

    pub fn update(user: &User, _environment: &Environment) -> bool {
        user.is_admin()
    }

    pub fn delete(user: &User, _environment: &Environment) -> bool {
        user.is_admin()
    }
}

#[factory(Environment)]
pub struct EnvironmentFactory;

impl EnvironmentFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Environment> {
        create!(Environment {
            key: fake.unique().slug(),
            description: fake.sentence(),
        })
    }

    pub fn protected(self) -> Self {
        self.state(|environment, _| environment.protected(true))
    }
}
