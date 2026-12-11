use laravel::model::{BelongsTo, Draft, Faker, HasMany, Hooks, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Environment, Flag, FlagRevision, TargetingRule};

/// A flag's state in one environment, in one revision. A missing row means the flag is off there.
#[model(hooks)]
pub struct FlagEnvironment {
    pub id: u64,
    /// Always the revision's flag, kept so a row knows its flag without a join.
    pub flag_id: u64,
    pub flag_revision_id: u64,
    pub environment_id: u64,
    #[default]
    pub enabled: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub flag: BelongsTo<Flag>,
    #[belongs_to]
    pub flag_revision: BelongsTo<FlagRevision>,
    #[belongs_to]
    pub environment: BelongsTo<Environment>,
    #[has_many]
    pub targeting_rules: HasMany<TargetingRule>,
}

impl Hooks for FlagEnvironment {
    /// A row created without a revision joins its flag's live one.
    async fn creating(row: &mut Draft<Self>) -> laravel::Result<()> {
        if row.get(FlagEnvironment::flag_revision_id).is_some() {
            return Ok(());
        }
        let Some(&flag_id) = row.get(FlagEnvironment::flag_id) else {
            return Ok(());
        };

        let flag = Flag::find_or_fail(flag_id).await?;
        row.set(FlagEnvironment::flag_revision_id, flag.live_revision_id()?);

        Ok(())
    }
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
