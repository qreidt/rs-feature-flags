use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Flag;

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
