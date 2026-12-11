use std::collections::BTreeSet;

use laravel::auth::policy;
use laravel::db::{self, Json};
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::evaluation::GroupDefinition;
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

/// A group as lists show it: sizes rather than members, since one group may hold 10,000 IDs.
#[derive(Clone, Debug, Serialize)]
pub struct GroupSummary {
    pub id: u64,
    pub key: String,
    pub name: String,
    pub description: Option<String>,
    pub kind: GroupKind,
    pub attribute: String,
    pub id_count: usize,
    pub condition_count: usize,
}

impl GroupSummary {
    /// Every group, by name.
    pub async fn all() -> laravel::Result<Vec<Self>> {
        let groups = SavedGroup::query().order_by(SavedGroup::name.asc()).get().await?;

        Ok(groups.iter().map(Self::from).collect())
    }

    /// The groups these conditions name, by name. A key with no group is left out.
    pub async fn named_in<'a>(conditions: impl IntoIterator<Item = &'a Condition>) -> laravel::Result<Vec<Self>> {
        let keys: BTreeSet<&str> = conditions.into_iter().filter_map(Condition::group_key).collect();
        if keys.is_empty() {
            return Ok(Vec::new());
        }

        let groups = SavedGroup::query()
            .filter(SavedGroup::key.is_in(keys))
            .order_by(SavedGroup::name.asc())
            .get()
            .await?;

        Ok(groups.iter().map(Self::from).collect())
    }
}

impl From<&SavedGroup> for GroupSummary {
    fn from(group: &SavedGroup) -> Self {
        Self {
            id: group.id,
            key: group.key.clone(),
            name: group.name.clone(),
            description: group.description.clone(),
            kind: group.kind,
            attribute: group.attribute.clone(),
            id_count: group.ids.len(),
            condition_count: group.conditions.len(),
        }
    }
}

/// A flag and environment with a rule naming a group, in its live revision, its open draft or
/// both.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct GroupUse {
    pub flag: String,
    pub environment: String,
    pub live: bool,
    pub draft: bool,
}

impl GroupUse {
    /// "checkout-redesign in production, live and draft".
    pub fn describe(&self) -> String {
        let revisions = match (self.live, self.draft) {
            (true, true) => "live and draft",
            (true, false) => "live",
            _ => "draft",
        };

        format!("{} in {}, {revisions}", self.flag, self.environment)
    }
}

impl SavedGroup {
    /// What evaluation reads: the IDs or the conditions, by kind.
    pub fn definition(&self) -> GroupDefinition {
        match self.kind {
            GroupKind::Ids => GroupDefinition::Ids(self.ids.iter().cloned().collect()),
            GroupKind::Conditions => GroupDefinition::Conditions(self.conditions.0.clone()),
        }
    }

    /// Every flag and environment whose live revision or open draft has a rule naming this group,
    /// by flag key and then environment.
    pub async fn uses(&self) -> laravel::Result<Vec<GroupUse>> {
        let names_this_group = db::any(Operator::GROUPS.map(|operator| {
            db::col("r.conditions").json_contains(json!([{ "operator": operator, "values": [&self.key] }]))
        }));
        let rows: Vec<(String, String, bool)> = db::table("targeting_rules as r")
            .join(
                "flag_environments as fe",
                db::col("fe.id").eq(db::col("r.flag_environment_id")),
            )
            .join(
                "flag_revisions as rev",
                db::col("rev.id").eq(db::col("fe.flag_revision_id")),
            )
            .join("flags as f", db::col("f.id").eq(db::col("rev.flag_id")))
            .join("environments as e", db::col("e.id").eq(db::col("fe.environment_id")))
            .filter(db::col("f.published_revision_id").eq(db::col("rev.id")) | db::col("rev.status").eq("draft"))
            .filter(names_this_group)
            .select((
                "f.key as flag",
                "e.key as environment",
                db::raw!("rev.status = 'draft'").alias("in_draft"),
            ))
            .order_by(db::col("f.key").asc())
            .order_by(db::col("e.id").asc())
            .get()
            .await?;

        let mut uses: Vec<GroupUse> = Vec::new();
        for (flag, environment, in_draft) in rows {
            match uses.last_mut() {
                Some(last) if last.flag == flag && last.environment == environment => {
                    last.live |= !in_draft;
                    last.draft |= in_draft;
                }
                _ => uses.push(GroupUse {
                    flag,
                    environment,
                    live: !in_draft,
                    draft: in_draft,
                }),
            }
        }

        Ok(uses)
    }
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
