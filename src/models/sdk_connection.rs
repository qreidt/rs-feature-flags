use laravel::model::{BelongsTo, Draft, Faker, Hooks, IntoCreate, create, factory, model};
use laravel::str;
use laravel::time::Timestamp;

use crate::models::Environment;

/// An app that reads one environment's flags. Its client key is public: it ships in the
/// app's code.
#[model(hooks)]
pub struct SdkConnection {
    pub id: u64,
    pub name: String,
    pub environment_id: u64,
    pub client_key: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub environment: BelongsTo<Environment>,
}

impl Hooks for SdkConnection {
    async fn creating(connection: &mut Draft<Self>) -> laravel::Result<()> {
        connection.set(SdkConnection::client_key, format!("sdk-{}", str::random(16)));

        Ok(())
    }
}

#[factory(SdkConnection)]
pub struct SdkConnectionFactory;

impl SdkConnectionFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<SdkConnection> {
        create!(SdkConnection {
            name: fake.company(),
            environment: Environment::factory(),
        })
    }
}
