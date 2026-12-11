use laravel::auth::policy;
use laravel::db::Json;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::User;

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
