use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::{Field, RuleError, ValidationRule, invalid};
use serde::Serialize;
use serde_json::{Map, Value};

use crate::evaluation::{self, Evaluation, FlagDefinition, Rollout, RuleDefinition};
use crate::models::{Environment, Flag, FlagEnvironment, TargetingRule};

const NOT_AN_OBJECT: &str = r#"Enter a JSON object, such as {"country": "BR"}."#;

#[laravel::input]
#[validate(authenticated)]
pub struct EvaluateFlag {
    #[validate(bail, required, max_length(10_000), JsonObject)]
    pub attributes: Option<String>,
}

/// Valid JSON isn't enough: an array, a string or a number can't be a user's attributes.
pub struct JsonObject;

impl ValidationRule for JsonObject {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let text = field.value.and_then(|value| value.as_str()).unwrap_or_default();

        match serde_json::from_str::<Map<String, Value>>(text) {
            Ok(_) => Ok(()),
            Err(_) => Err(field.reject(NOT_AN_OBJECT)),
        }
    }
}

#[derive(Serialize)]
struct EnvironmentEvaluation {
    environment_id: u64,
    #[serde(flatten)]
    evaluation: Evaluation,
}

/// Saves nothing. The attributes come in the body, so they stay out of the URL and the logs.
pub async fn store(mut flag: Flag, Valid(input): Valid<EvaluateFlag>) -> laravel::Result<Redirect> {
    let Ok(attributes) = serde_json::from_str::<Map<String, Value>>(input.attributes.as_deref().unwrap_or_default())
    else {
        invalid!(attributes => NOT_AN_OBJECT);
    };

    flag.load(
        Flag::flag_environments.with(FlagEnvironment::targeting_rules.query(|rules| {
            rules
                .order_by(TargetingRule::position.asc())
                .order_by(TargetingRule::id.asc())
        })),
    )
    .await?;
    let environments = Environment::query().order_by(Environment::id.asc()).get().await?;

    let evaluations: Vec<_> = environments
        .iter()
        .map(|environment| {
            let row = flag
                .flag_environments
                .iter()
                .find(|row| row.environment_id == environment.id);

            EnvironmentEvaluation {
                environment_id: environment.id,
                evaluation: evaluation::evaluate(&definition(&flag, row), &attributes),
            }
        })
        .collect();

    inertia::flash("evaluations", evaluations)?;

    Ok(redirect!(super::show, &flag))
}

/// What `evaluate` needs from a flag in one environment. With no row, the flag is off there.
fn definition(flag: &Flag, row: Option<&FlagEnvironment>) -> FlagDefinition {
    let rules = row.map(|row| &row.targeting_rules[..]).unwrap_or_default();

    FlagDefinition {
        key: flag.key.clone(),
        enabled: row.is_some_and(|row| row.enabled),
        default_value: flag.default_value.clone(),
        rules: rules
            .iter()
            .map(|rule| RuleDefinition {
                id: rule.id,
                conditions: rule.conditions.0.clone(),
                rollout: rule.rollout_percentage.map(|percentage| Rollout {
                    // A negative percentage can't be saved, but if one were, it pauses the rule
                    // rather than serving everyone.
                    percentage: u32::try_from(percentage).unwrap_or(0),
                    hash_attribute: rule.hash_attribute.clone(),
                }),
                value: rule.value.clone(),
            })
            .collect(),
    }
}
