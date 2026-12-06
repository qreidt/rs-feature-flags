use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::SdkConnection;

#[model(route_key = "key")]
pub struct Environment {
    pub id: u64,
    pub key: String,
    pub description: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub sdk_connections: HasMany<SdkConnection>,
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
}
