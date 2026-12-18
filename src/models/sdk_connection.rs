use laravel::auth::policy;
use laravel::model::{BelongsTo, Draft, Faker, Hooks, IntoCreate, create, factory, model};
use laravel::str;
use laravel::time::Timestamp;

use crate::models::{Environment, Project, User};

/// An app that reads one environment's flags, or one project's flags there. Its client key is
/// public: it ships in the app's code.
#[model(hooks)]
pub struct SdkConnection {
    pub id: u64,
    pub name: String,
    pub environment_id: u64,
    /// `None` reads every flag.
    pub project_id: Option<u64>,
    pub client_key: String,
    /// The newest request counted, `None` before the first.
    pub last_used_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub environment: BelongsTo<Environment>,
    #[belongs_to]
    pub project: BelongsTo<Option<Project>>,
}

impl Hooks for SdkConnection {
    async fn creating(connection: &mut Draft<Self>) -> laravel::Result<()> {
        connection.set(SdkConnection::client_key, format!("sdk-{}", str::random(16)));

        Ok(())
    }
}

/// Editors and admins manage connections: their keys are public and read flags only.
pub struct SdkConnectionPolicy;

#[policy]
impl SdkConnectionPolicy {
    pub fn create(user: &User) -> bool {
        user.can_edit()
    }

    pub fn update(user: &User, _connection: &SdkConnection) -> bool {
        user.can_edit()
    }

    pub fn delete(user: &User, _connection: &SdkConnection) -> bool {
        user.can_edit()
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
