use laravel::auth::policy;
use laravel::db::Json;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Condition, Operator, User};

/// A reusable list of IDs, like beta testers, or set of conditions, like internal staff, that
/// rules point at by key. Groups aren't revisioned: a change reaches every rule using one at once.
#[model(route_key = "key")]
pub struct SavedGroup {
    pub id: u64,
    pub key: String,
    pub name: String,
    pub description: Option<String>,
    pub kind: GroupKind,
    /// The attribute an ID list holds. Unused by condition groups.
    #[default]
    pub attribute: String,
    /// At most 10,000, since every payload that uses the group carries them all.
    #[default]
    pub ids: Json<Vec<String>>,
    /// Every one must match. They never name another group.
    #[default]
    pub conditions: Json<Vec<Condition>>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum GroupKind {
    Ids,
    Conditions,
}

/// Everyone reads groups. Editors and admins add, change or remove them.
pub struct SavedGroupPolicy;

#[policy]
impl SavedGroupPolicy {
    pub fn create(user: &User) -> bool {
        user.can_edit()
    }

    pub fn update(user: &User, _group: &SavedGroup) -> bool {
        user.can_edit()
    }

    pub fn delete(user: &User, _group: &SavedGroup) -> bool {
        user.can_edit()
    }
}

#[factory(SavedGroup)]
pub struct SavedGroupFactory;

impl SavedGroupFactory {
    /// An ID list by default, the more common kind.
    fn definition(fake: &mut Faker) -> impl IntoCreate<SavedGroup> {
        let first: u32 = fake.number(1..=999_000);
        let ids = (first..first + 3).map(|n| format!("u_{n}")).collect();

        create!(SavedGroup {
            key: fake.unique().slug(),
            name: fake.company(),
            description: fake.sentence(),
            kind: GroupKind::Ids,
            attribute: "id",
            ids: Json::<Vec<String>>(ids),
        })
    }

    pub fn ids(self) -> Self {
        self.state(|group, _| group.kind(GroupKind::Ids))
    }

    pub fn conditions(self) -> Self {
        self.state(|group, _| {
            let conditions = vec![Condition::new("email", Operator::Contains, &["@example.com"])];
            group
                .kind(GroupKind::Conditions)
                .ids(Json(Vec::<String>::new()))
                .conditions(Json(conditions))
        })
    }
}
