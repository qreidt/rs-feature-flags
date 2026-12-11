use std::collections::{BTreeMap, HashSet};

use laravel::auth::policy;
use laravel::db::{self, Json};
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::evaluation;
use crate::models::{Condition, GroupKind, Operator, SavedGroup, User};

/// An attribute apps send, declared with a type so the admin can offer only the operators and
/// values that fit it. The schema guides the admin only: evaluation never reads it, and apps may
/// send attributes it doesn't declare.
#[model(route_key = "key")]
pub struct Attribute {
    pub id: u64,
    /// Exactly as apps send it, dots included, like `account.plan`.
    pub key: String,
    /// Fixed once created, since a change could break rules that use the attribute.
    pub data_type: DataType,
    /// In order. Used by enums only.
    #[default]
    pub enum_values: Json<Vec<String>>,
    pub description: Option<String>,
    /// It names a user or account, so it can pick rollout buckets and back ID groups.
    #[default]
    pub identifier: bool,
    /// Left out of the rule builder, but still read by rules that already use it.
    #[default]
    pub archived: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum DataType {
    String,
    Number,
    Boolean,
    Enum,
}

impl DataType {
    /// The value operators a condition on this type may use, in the order forms offer them.
    pub fn operators(self) -> &'static [Operator] {
        use Operator::*;

        match self {
            Self::String => &[Equals, NotEquals, In, NotIn, Contains],
            Self::Number => &[
                Equals,
                NotEquals,
                In,
                NotIn,
                GreaterThan,
                GreaterThanOrEqual,
                LessThan,
                LessThanOrEqual,
            ],
            Self::Boolean => &[Equals, NotEquals],
            Self::Enum => &[Equals, NotEquals, In, NotIn],
        }
    }

    /// The type as a message names it: "a number".
    pub fn words(self) -> &'static str {
        match self {
            Self::String => "a string",
            Self::Number => "a number",
            Self::Boolean => "a boolean",
            Self::Enum => "an enum",
        }
    }
}

impl Attribute {
    /// The attributes rules may name: the unarchived ones, by key. While it's empty, rules take
    /// any attribute name.
    pub async fn schema() -> laravel::Result<Vec<Self>> {
        Self::query()
            .filter(Self::archived.eq(false))
            .order_by(Self::key.asc())
            .get()
            .await
    }

    /// Whether a condition on this attribute may use `operator`. The ID group operators compare
    /// IDs, so they need an identifier; the condition group operators don't read the attribute.
    pub fn allows(&self, operator: Operator) -> bool {
        match operator.group_kind() {
            Some(GroupKind::Ids) => self.identifier,
            Some(GroupKind::Conditions) => true,
            None => self.data_type.operators().contains(&operator),
        }
    }

    /// Why a condition's value doesn't fit this attribute's type, if it doesn't.
    pub fn value_error(&self, value: &str) -> Option<String> {
        match self.data_type {
            DataType::String => None,
            DataType::Number => evaluation::number(value)
                .is_none()
                .then(|| "Enter a number.".to_owned()),
            DataType::Boolean => (!matches!(value, "true" | "false")).then(|| "Choose true or false.".to_owned()),
            DataType::Enum => (!self.enum_values.iter().any(|known| known == value))
                .then(|| format!("{value} isn't one of {}'s values.", self.key)),
        }
    }
}

/// How many live or draft rules and saved groups name an attribute. One in use is archived
/// rather than deleted.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct AttributeUse {
    pub rules: usize,
    pub groups: usize,
}

/// A rule's origin, conditions, hash attribute and rollout percentage.
type RuleNames = (u64, Json<Vec<Condition>>, String, Option<i32>);

impl AttributeUse {
    pub fn is_unused(&self) -> bool {
        self.rules == 0 && self.groups == 0
    }

    /// The counts of every attribute key that something names, declared or not, by key.
    pub async fn all() -> laravel::Result<BTreeMap<String, Self>> {
        // Rules of each flag's live revision and open draft. A draft copies its rules, so a rule
        // and its copy share an origin and count once.
        let rules: Vec<RuleNames> = db::table("targeting_rules as r")
            .join(
                "flag_environments as fe",
                db::col("fe.id").eq(db::col("r.flag_environment_id")),
            )
            .join(
                "flag_revisions as rev",
                db::col("rev.id").eq(db::col("fe.flag_revision_id")),
            )
            .join("flags as f", db::col("f.id").eq(db::col("rev.flag_id")))
            .filter(db::col("f.published_revision_id").eq(db::col("rev.id")) | db::col("rev.status").eq("draft"))
            .select((
                "r.origin_id",
                "r.conditions",
                "r.hash_attribute",
                "r.rollout_percentage",
            ))
            .get()
            .await?;
        let mut rules_by_key: BTreeMap<String, HashSet<u64>> = BTreeMap::new();
        for (origin_id, conditions, hash_attribute, rollout_percentage) in rules {
            let named = conditions
                .iter()
                .filter(|condition| condition.operator.reads_attribute())
                .map(|condition| condition.attribute.clone())
                .chain(rollout_percentage.map(|_| hash_attribute));
            for key in named.filter(|key| !key.is_empty()) {
                rules_by_key.entry(key).or_default().insert(origin_id);
            }
        }

        let mut uses: BTreeMap<String, Self> = rules_by_key
            .into_iter()
            .map(|(key, origins)| {
                let counts = Self {
                    rules: origins.len(),
                    groups: 0,
                };
                (key, counts)
            })
            .collect();
        for group in SavedGroup::query().get().await? {
            let named: HashSet<&str> = match group.kind {
                GroupKind::Ids => HashSet::from([group.attribute.as_str()]),
                GroupKind::Conditions => group
                    .conditions
                    .iter()
                    .map(|condition| condition.attribute.as_str())
                    .collect(),
            };
            for key in named {
                uses.entry(key.to_owned()).or_default().groups += 1;
            }
        }

        Ok(uses)
    }

    pub async fn of(key: &str) -> laravel::Result<Self> {
        Ok(Self::all().await?.remove(key).unwrap_or_default())
    }
}

/// Everyone reads the schema. Editors and admins add, change or remove attributes.
pub struct AttributePolicy;

#[policy]
impl AttributePolicy {
    pub fn create(user: &User) -> bool {
        user.can_edit()
    }

    pub fn update(user: &User, _attribute: &Attribute) -> bool {
        user.can_edit()
    }

    pub fn delete(user: &User, _attribute: &Attribute) -> bool {
        user.can_edit()
    }
}

#[factory(Attribute)]
pub struct AttributeFactory;

impl AttributeFactory {
    /// A string by default, the most common type.
    fn definition(fake: &mut Faker) -> impl IntoCreate<Attribute> {
        create!(Attribute {
            key: fake.unique().slug(),
            data_type: DataType::String,
            description: fake.sentence(),
        })
    }

    pub fn string(self) -> Self {
        self.state(|attribute, _| attribute.data_type(DataType::String))
    }

    pub fn number(self) -> Self {
        self.state(|attribute, _| attribute.data_type(DataType::Number))
    }

    pub fn boolean(self) -> Self {
        self.state(|attribute, _| attribute.data_type(DataType::Boolean))
    }

    pub fn enumeration(self, values: &[&str]) -> Self {
        let values: Vec<String> = values.iter().map(|&value| value.to_owned()).collect();
        self.state(move |attribute, _| attribute.data_type(DataType::Enum).enum_values(Json(values.clone())))
    }

    pub fn identifier(self) -> Self {
        self.state(|attribute, _| attribute.identifier(true))
    }

    pub fn archived(self) -> Self {
        self.state(|attribute, _| attribute.archived(true))
    }
}
