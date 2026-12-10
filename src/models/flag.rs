use laravel::auth::policy;
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::{Number, Value, json};

use crate::models::{Environment, FlagEnvironment, FlagRevision, Project, User};

#[model(route_key = "key")]
pub struct Flag {
    pub id: u64,
    pub key: String,
    pub value_type: ValueType,
    pub description: Option<String>,
    /// A copy of the live revision's, so lists and payloads read it without a join.
    pub default_value: Value,
    pub project_id: Option<u64>,
    /// The live revision. `None` only between the flag's insert and its first revision's.
    pub published_revision_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub project: BelongsTo<Option<Project>>,
    #[has_many]
    pub revisions: HasMany<FlagRevision>,
    #[belongs_to(foreign_key = "published_revision_id")]
    pub published_revision: BelongsTo<Option<FlagRevision>>,
}

impl Flag {
    /// The live revision's id. Every flag has one, unless it was inserted quietly, which skips the
    /// listener that publishes revision 1.
    pub fn live_revision_id(&self) -> laravel::Result<u64> {
        self.published_revision_id
            .ok_or_else(|| laravel::Error::msg(format!("the flag {} has no published revision", self.key)))
    }

    /// The live revision's rows, as loaded through `published_revision`.
    pub fn live_rows(&self) -> &[FlagEnvironment] {
        self.published_revision
            .as_ref()
            .map(|revision| &revision.flag_environments[..])
            .unwrap_or_default()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ValueType {
    Boolean,
    String,
    Number,
    Json,
}

impl ValueType {
    /// Turns the text a form submits into a value of this type, or `None` when it doesn't fit.
    pub fn parse(self, input: &str) -> Option<Value> {
        match self {
            Self::Boolean => match input {
                "true" => Some(Value::Bool(true)),
                "false" => Some(Value::Bool(false)),
                _ => None,
            },
            Self::String => Some(Value::String(input.to_owned())),
            Self::Number => serde_json::from_str::<Number>(input.trim()).ok().map(Value::Number),
            Self::Json => serde_json::from_str(input).ok(),
        }
    }

    /// What `parse` accepts, worded to finish "The default value must be ...".
    pub fn expected(self) -> &'static str {
        match self {
            Self::Boolean => "true or false",
            Self::String => "text",
            Self::Number => "a number",
            Self::Json => "valid JSON",
        }
    }
}

/// Editors and admins change flags, and everything on a flag's page that saves: switches, rules,
/// their order and rollouts, which go to the flag's draft in every environment, protected or not.
pub struct FlagPolicy;

#[policy]
impl FlagPolicy {
    pub fn create(user: &User) -> bool {
        user.can_edit()
    }

    pub fn update(user: &User, _flag: &Flag) -> bool {
        user.can_edit()
    }

    pub fn delete(user: &User, _flag: &Flag) -> bool {
        user.can_edit()
    }

    /// Publishing a draft. `protected` holds the protected environments it reaches, which only
    /// admins publish to.
    pub fn publish(user: &User, _flag: &Flag, protected: &[Environment]) -> bool {
        user.is_admin() || (user.can_edit() && protected.is_empty())
    }
}

#[factory(Flag)]
pub struct FlagFactory;

impl FlagFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Flag> {
        create!(Flag {
            key: fake.unique().slug(),
            value_type: ValueType::Boolean,
            description: fake.sentence(),
            default_value: json!(false),
        })
    }

    pub fn string(self) -> Self {
        self.state(|flag, fake| flag.value_type(ValueType::String).default_value(json!(fake.word())))
    }

    pub fn number(self) -> Self {
        self.state(|flag, fake| {
            flag.value_type(ValueType::Number)
                .default_value(json!(fake.number(1..=100)))
        })
    }

    pub fn json(self) -> Self {
        self.state(|flag, _| {
            flag.value_type(ValueType::Json)
                .default_value(json!({ "enabled": true }))
        })
    }
}
