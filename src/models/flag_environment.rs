use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Environment, Flag};

/// A flag's state in one environment. A missing row means the flag is off there.
#[model]
pub struct FlagEnvironment {
    pub id: u64,
    pub flag_id: u64,
    pub environment_id: u64,
    #[default]
    pub enabled: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub flag: BelongsTo<Flag>,
    #[belongs_to]
    pub environment: BelongsTo<Environment>,
}

#[factory(FlagEnvironment)]
pub struct FlagEnvironmentFactory;

impl FlagEnvironmentFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<FlagEnvironment> {
        create!(FlagEnvironment {
            flag: Flag::factory(),
            environment: Environment::factory(),
            enabled: true,
        })
    }
}
