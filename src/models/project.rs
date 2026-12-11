use laravel::auth::policy;
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{ApiKey, Flag, SdkConnection, User};

/// A group of related flags, like everything for checkout. A flag is in at most one, and a
/// project can't be deleted while a flag is in it.
#[model(route_key = "key")]
pub struct Project {
    pub id: u64,
    pub key: String,
    pub name: String,
    pub description: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub flags: HasMany<Flag>,
    #[has_many]
    pub sdk_connections: HasMany<SdkConnection>,
    #[has_many]
    pub api_keys: HasMany<ApiKey>,
}

/// Everyone reads projects. Only admins add, change or remove them.
pub struct ProjectPolicy;

#[policy]
impl ProjectPolicy {
    pub fn create(user: &User) -> bool {
        user.is_admin()
    }

    pub fn update(user: &User, _project: &Project) -> bool {
        user.is_admin()
    }

    pub fn delete(user: &User, _project: &Project) -> bool {
        user.is_admin()
    }
}

#[factory(Project)]
pub struct ProjectFactory;

impl ProjectFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Project> {
        create!(Project {
            key: fake.unique().slug(),
            name: fake.company(),
            description: fake.sentence(),
        })
    }
}
