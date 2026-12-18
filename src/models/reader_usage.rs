use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{ApiKey, SdkConnection};

/// The requests one reader made in one hour, either an SDK connection or an API key, as
/// `reader_usage::flush` writes them.
#[model(table = "reader_usage")]
pub struct ReaderUsage {
    pub id: u64,
    pub sdk_connection_id: Option<u64>,
    pub api_key_id: Option<u64>,
    /// The start of the hour.
    pub hour: Timestamp,
    pub requests: i64,
    /// The 304s among them: an app that already held the payload.
    pub unchanged: i64,

    #[belongs_to]
    pub sdk_connection: BelongsTo<Option<SdkConnection>>,
    #[belongs_to]
    pub api_key: BelongsTo<Option<ApiKey>>,
}

#[factory(ReaderUsage)]
pub struct ReaderUsageFactory;

impl ReaderUsageFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<ReaderUsage> {
        create!(ReaderUsage {
            sdk_connection: SdkConnection::factory(),
            hour: laravel::now().timestamp(),
            requests: 1,
            unchanged: 0,
        })
    }
}
