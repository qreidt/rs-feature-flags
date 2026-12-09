use laravel::auth::policy;
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::{Number, Value, json};

use crate::models::{Environment, FlagEnvironment, Project, User};

#[model(route_key = "key")]
pub struct Flag {
    pub id: u64,
    pub key: String,
    pub value_type: ValueType,
    pub description: Option<String>,
    pub default_value: Value,
    pub project_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub flag_environments: HasMany<FlagEnvironment>,
    #[belongs_to]
    pub project: BelongsTo<Option<Project>>,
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
/// their order and rollouts.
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

    /// A flag's switch, rules, order and rollouts in one environment. A protected environment is
    /// for admins only.
    pub fn update_environment(user: &User, _flag: &Flag, environment: &Environment) -> bool {
        user.is_admin() || (user.can_edit() && !environment.protected)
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
