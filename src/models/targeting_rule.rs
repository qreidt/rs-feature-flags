use laravel::db::Json;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::evaluation::Rollout;
use crate::models::{FlagEnvironment, GroupKind};

/// One rule of a flag in one environment. Rules run in `position` order, and the first whose
/// conditions all match serves its value.
#[model]
pub struct TargetingRule {
    pub id: u64,
    pub flag_environment_id: u64,
    /// The rule's identity across revisions: the id of the first rule in a chain of copies, or its
    /// own id when it's new, which a database trigger fills in. Apps see this as the rule's id.
    #[default]
    pub origin_id: u64,
    pub position: i32,
    pub description: Option<String>,
    pub conditions: Json<Vec<Condition>>,
    pub value: Value,
    /// The share of matching users who get the value, from 0 to 100. `None` serves every
    /// matching user, and `Some(0)` pauses the rule.
    pub rollout_percentage: Option<i32>,
    /// The attribute whose value picks a user's bucket. Only read when there's a percentage.
    #[default]
    pub hash_attribute: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub flag_environment: BelongsTo<FlagEnvironment>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Condition {
    pub attribute: String,
    pub operator: Operator,
    pub values: Vec<String>,
}

impl Condition {
    pub fn new(attribute: &str, operator: Operator, values: &[&str]) -> Self {
        Self {
            attribute: attribute.to_owned(),
            operator,
            values: values.iter().map(|&value| value.to_owned()).collect(),
        }
    }

    /// The key of the group a group operator names.
    pub fn group_key(&self) -> Option<&str> {
        self.operator
            .names_a_group()
            .then(|| self.values.first().map(String::as_str))
            .flatten()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Operator {
    Equals,
    NotEquals,
    In,
    NotIn,
    Contains,
    GreaterThan,
    GreaterThanOrEqual,
    LessThan,
    LessThanOrEqual,
    /// The attribute's text is among an ID group's IDs.
    InGroup,
    NotInGroup,
    /// Every one of a condition group's conditions matches. The condition's own attribute isn't
    /// read.
    MatchesGroup,
    NotMatchesGroup,
}

impl Operator {
    /// The operators whose one value is a saved group's key.
    pub const GROUPS: [Self; 4] = [
        Self::InGroup,
        Self::NotInGroup,
        Self::MatchesGroup,
        Self::NotMatchesGroup,
    ];

    pub fn names_a_group(self) -> bool {
        self.group_kind().is_some()
    }

    /// The kind of group the operator's value must name.
    pub fn group_kind(self) -> Option<GroupKind> {
        match self {
            Self::InGroup | Self::NotInGroup => Some(GroupKind::Ids),
            Self::MatchesGroup | Self::NotMatchesGroup => Some(GroupKind::Conditions),
            _ => None,
        }
    }

    /// Whether the condition reads its own attribute. A condition group's conditions name theirs.
    pub fn reads_attribute(self) -> bool {
        self.group_kind() != Some(GroupKind::Conditions)
    }

    /// Takes a list of values. Every other operator takes one.
    pub fn takes_a_list(self) -> bool {
        matches!(self, Self::In | Self::NotIn)
    }

    pub fn is_numeric(self) -> bool {
        matches!(
            self,
            Self::GreaterThan | Self::GreaterThanOrEqual | Self::LessThan | Self::LessThanOrEqual
        )
    }
}

impl TargetingRule {
    /// The rule's share of matching users, or `None` when it serves them all.
    pub fn rollout(&self) -> Option<Rollout> {
        self.rollout_percentage.map(|percentage| Rollout {
            // A negative percentage can't be saved, but if one were, it pauses the rule rather
            // than serving everyone.
            percentage: u32::try_from(percentage).unwrap_or(0),
            hash_attribute: self.hash_attribute.clone(),
        })
    }
}

#[factory(TargetingRule)]
pub struct TargetingRuleFactory;

impl TargetingRuleFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<TargetingRule> {
        let conditions = Json(vec![Condition::new("country", Operator::Equals, &["BR"])]);

        create!(TargetingRule {
            flag_environment: FlagEnvironment::factory(),
            position: 1,
            description: fake.sentence(),
            conditions,
            value: json!(true),
        })
    }

    pub fn rollout(self, percentage: i32) -> Self {
        self.state(move |rule, _| rule.rollout_percentage(percentage))
    }
}
