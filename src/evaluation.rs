use std::cmp::Ordering;
use std::collections::BTreeMap;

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
    pub default_value: Value,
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
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RuleDefinition {
    pub id: u64,
    pub conditions: Vec<Condition>,
    /// `None` serves every user who matches the conditions.
    #[serde(default)]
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
pub fn evaluate(flag: &FlagDefinition, attributes: &Map<String, Value>) -> Evaluation {
    if !flag.enabled {
        return Evaluation {
            value: None,
            reason: Reason::Off,
        };
    }

    let matching = flag.rules.iter().find(|rule| {
        rule.conditions.iter().all(|condition| matches(condition, attributes))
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
            value: Some(flag.default_value.clone()),
            reason: Reason::Default,
        },
    }
}

fn matches(condition: &Condition, attributes: &Map<String, Value>) -> bool {
    let Some(actual) = attributes.get(&condition.attribute).and_then(text) else {
        return false;
    };
    let values = &condition.values;
    let first = values.first().map(String::as_str);
    let compared = || first.and_then(|expected| compare(&actual, expected));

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
