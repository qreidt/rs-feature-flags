use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Number, Value};

use crate::models::{Condition, Operator};

/// Everything evaluation needs about one flag in one environment. A flag with no
/// `flag_environments` row there is `enabled: false`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FlagDefinition {
    /// Seeds every bucket, so a user keeps theirs in each environment and rule.
    pub key: String,
    pub enabled: bool,
    /// `None` for an off flag, which never serves it. An on flag's JSON `null` still goes out, since
    /// SDKs before 0.3.1 give `undefined` without it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_value: Option<Value>,
    /// In position order.
    pub rules: Vec<RuleDefinition>,
}

/// What `GET /api/sdk/{client_key}` serves, and the SDK reads: every flag of one environment.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Payload {
    /// The environment's key.
    pub environment: String,
    /// Sorted by key, so the same flags always give the same body and the same ETag.
    pub features: BTreeMap<String, FlagDefinition>,
    /// Changes when the groups do. An app that names it gets the payload without them.
    pub groups_version: String,
    /// Only the groups the features' rules name. Missing, from an older server, reads as none.
    #[serde(default)]
    pub saved_groups: SavedGroups,
}

/// Saved groups by key, as evaluation reads them.
pub type SavedGroups = BTreeMap<String, GroupDefinition>;

/// A saved group's members: `{"ids": [...]}` or `{"conditions": [...]}`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GroupDefinition {
    /// A set, so a payload always lists them sorted, and a lookup in 10,000 stays cheap.
    Ids(BTreeSet<String>),
    /// Every one must match. They never name another group.
    Conditions(Vec<Condition>),
}

/// For a group's own conditions, which can't name another group.
static NO_GROUPS: SavedGroups = BTreeMap::new();

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RuleDefinition {
    pub id: u64,
    pub conditions: Vec<Condition>,
    /// `None` serves every user who matches the conditions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rollout: Option<Rollout>,
    pub value: Value,
}

/// The share of matching users a rule serves, picked by the bucket of one attribute.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rollout {
    /// From 0 to 100. `0` serves nobody.
    pub percentage: u32,
    pub hash_attribute: String,
}

/// What one user gets: `{"value": true, "reason": "rule", "rule_id": 4}`.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Evaluation {
    pub value: Option<Value>,
    #[serde(flatten)]
    pub reason: Reason,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "reason", rename_all = "snake_case")]
pub enum Reason {
    Off,
    Rule { rule_id: u64 },
    Default,
}

/// Feature 5's TypeScript SDK ports this line for line, and both run
/// `tests/fixtures/evaluation-cases.json`.
pub fn evaluate(flag: &FlagDefinition, attributes: &Map<String, Value>, groups: &SavedGroups) -> Evaluation {
    if !flag.enabled {
        return Evaluation {
            value: None,
            reason: Reason::Off,
        };
    }

    let matching = flag.rules.iter().find(|rule| {
        rule.conditions
            .iter()
            .all(|condition| matches(condition, attributes, groups))
            && rule
                .rollout
                .as_ref()
                .is_none_or(|rollout| includes(rollout, &flag.key, attributes))
    });

    match matching {
        Some(rule) => Evaluation {
            value: Some(rule.value.clone()),
            reason: Reason::Rule { rule_id: rule.id },
        },
        None => Evaluation {
            value: flag.default_value.clone(),
            reason: Reason::Default,
        },
    }
}

/// An unknown group, or one of the wrong kind, fails the condition, `not_` operators included, as a
/// missing attribute does.
fn matches(condition: &Condition, attributes: &Map<String, Value>, groups: &SavedGroups) -> bool {
    let values = &condition.values;
    let first = values.first().map(String::as_str);
    let group = first.and_then(|key| groups.get(key));

    if let Operator::MatchesGroup | Operator::NotMatchesGroup = condition.operator {
        let Some(GroupDefinition::Conditions(conditions)) = group else {
            return false;
        };
        let all = conditions
            .iter()
            .all(|condition| matches(condition, attributes, &NO_GROUPS));

        return all == (condition.operator == Operator::MatchesGroup);
    }

    let Some(actual) = attributes.get(&condition.attribute).and_then(text) else {
        return false;
    };
    let compared = || first.and_then(|expected| compare(&actual, expected));
    let ids = || match group {
        Some(GroupDefinition::Ids(ids)) => Some(ids),
        _ => None,
    };

    match condition.operator {
        Operator::Equals => first == Some(actual.as_str()),
        Operator::NotEquals => first.is_some_and(|expected| expected != actual),
        Operator::In => values.contains(&actual),
        Operator::NotIn => !values.contains(&actual),
        Operator::Contains => first.is_some_and(|expected| actual.contains(expected)),
        Operator::GreaterThan => compared().is_some_and(Ordering::is_gt),
        Operator::GreaterThanOrEqual => compared().is_some_and(Ordering::is_ge),
        Operator::LessThan => compared().is_some_and(Ordering::is_lt),
        Operator::LessThanOrEqual => compared().is_some_and(Ordering::is_le),
        Operator::InGroup => ids().is_some_and(|ids| ids.contains(&actual)),
        Operator::NotInGroup => ids().is_some_and(|ids| !ids.contains(&actual)),
        // Answered above, without the attribute.
        Operator::MatchesGroup | Operator::NotMatchesGroup => false,
    }
}

/// A missing or `null` hash attribute, an array or an object has no bucket, so the user
/// is never in.
fn includes(rollout: &Rollout, flag_key: &str, attributes: &Map<String, Value>) -> bool {
    attributes
        .get(&rollout.hash_attribute)
        .and_then(text)
        .is_some_and(|value| bucket(flag_key, &value) < rollout.percentage.saturating_mul(100))
}

/// `null`, arrays and objects have no text, so they fail every condition.
fn text(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text.clone()),
        Value::Number(number) => Some(number_text(number)),
        Value::Bool(flag) => Some(flag.to_string()),
        Value::Null | Value::Array(_) | Value::Object(_) => None,
    }
}

/// JavaScript's `String(value)`: `10.0` prints as `10`, where `Number`'s own `Display`
/// prints `10.0`.
fn number_text(number: &Number) -> String {
    match (number.as_i64(), number.as_u64(), number.as_f64()) {
        (Some(integer), _, _) => integer.to_string(),
        (_, Some(integer), _) => integer.to_string(),
        (_, _, Some(float)) => float.to_string(),
        _ => number.to_string(),
    }
}

fn compare(actual: &str, expected: &str) -> Option<Ordering> {
    number(actual)?.partial_cmp(&number(expected)?)
}

/// A user's place from 0 to 9,999 in every rollout of a flag. Feature 5's SDK ports it and
/// runs `tests/fixtures/bucket-cases.json`. Hashing the first hash's text again spreads
/// sequential ids such as `u_1` and `u_2` evenly.
pub fn bucket(flag_key: &str, value: &str) -> u32 {
    let first = fnv1a32(format!("{flag_key}:{value}").as_bytes());

    fnv1a32(first.to_string().as_bytes()) % 10_000
}

fn fnv1a32(bytes: &[u8]) -> u32 {
    bytes.iter().fold(2_166_136_261, |hash, &byte| {
        (hash ^ u32::from(byte)).wrapping_mul(16_777_619)
    })
}

/// Exactly a JSON number: no surrounding spaces, `+`, `NaN` or `Infinity`. Rule
/// validation uses it too, so a value an admin saves can always compare.
pub fn number(text: &str) -> Option<f64> {
    if text.trim() != text {
        return None;
    }

    serde_json::from_str(text).ok()
}
