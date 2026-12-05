use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Environment, Flag, TargetingRule};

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
    #[has_many]
    pub targeting_rules: HasMany<TargetingRule>,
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
