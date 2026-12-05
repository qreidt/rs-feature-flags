use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[model]
pub struct Flag {
    pub id: u64,
    pub key: String,
    pub value_type: ValueType,
    pub description: Option<String>,
    pub default_value: Value,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ValueType {
    Boolean,
    String,
    Number,
    Json,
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
