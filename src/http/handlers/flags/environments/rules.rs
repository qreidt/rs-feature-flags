use laravel::db::{self, Json};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{Field, Rule, RuleError, Rules, ValidatesRequest, ValidationRule, invalid};
use serde_json::Value;

use crate::actions::revisions;
use crate::evaluation;
use crate::http::handlers::flags::{self, FitsValueType};
use crate::models::{
    Condition, Environment, Flag, FlagEnvironment, FlagPolicy, GroupKind, GroupSummary, Operator, SavedGroup,
    TargetingRule, User,
};

pub mod position;
pub mod rollout;

#[laravel::input]
pub struct NewTargetingRule {
    #[validate(max_length(255))]
    pub description: Option<String>,
    #[validate(max_items(20))]
    pub conditions: Vec<NewCondition>,
    pub value: Option<String>,
    // Text rather than a number, so `2.5` fails this rule instead of decoding, which would hide
    // the other fields' errors.
    #[validate(regex(r"\A(?:100|[1-9]?[0-9])\z").message("Enter a whole number from 0 to 100."))]
    pub rollout_percentage: Option<String>,
    #[validate(
        bail,
        required_with(rollout_percentage).message("Enter the attribute to bucket users by."),
        label = "attribute",
        max_length(64),
        regex(r"\A[A-Za-z_][A-Za-z0-9_-]*\z").message(
            "The attribute may only use letters, digits, dashes and underscores, and must not start with a digit or dash."
        ),
    )]
    pub hash_attribute: Option<String>,
}

impl NewTargetingRule {
    /// The percentage and the attribute to save. With no percentage the attribute goes back to
    /// `id`, so turning a rollout off leaves nothing behind.
    fn rollout(&self) -> (Option<i32>, String) {
        let percentage = self.rollout_percentage.as_deref().and_then(|text| text.parse().ok());
        let hash_attribute = match percentage {
            Some(_) => self.hash_attribute.clone().unwrap_or_default(),
            None => "id".to_string(),
        };

        (percentage, hash_attribute)
    }
}

#[laravel::input]
pub struct NewCondition {
    // An `Option`, so a blank attribute is a rule error rather than a decoding error. A decoding
    // error would skip the `rules` hook, and with it the served value's error.
    #[validate(
        bail,
        AttributeRequired,
        label = "attribute",
        max_length(64),
        regex(r"\A[A-Za-z_][A-Za-z0-9_-]*\z").message(
            "The attribute may only use letters, digits, dashes and underscores, and must not start with a digit or dash."
        ),
    )]
    pub attribute: Option<String>,
    #[validate(required, label = "operator")]
    pub operator: Operator,
    #[validate(bail, label = "values", HasValues, each(required, max_length(255)), FitsOperator)]
    pub values: Vec<String>,
}

impl ValidatesRequest for NewTargetingRule {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        let flag: Flag = request.model("flag").await?;

        request.can(FlagPolicy::update, &flag).await
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let flag: Flag = request.model("flag").await?;

        Ok(rules.field("value", [Rule::custom(FitsValueType(Some(flag.value_type)))]))
    }
}

impl From<NewCondition> for Condition {
    fn from(input: NewCondition) -> Self {
        let attribute = match input.operator.reads_attribute() {
            true => input.attribute.unwrap_or_default(),
            false => String::new(),
        };

        Self {
            attribute,
            operator: input.operator,
            values: input.values,
        }
    }
}

/// The operator in the same list item as `field`, if it's a known one.
fn operator_beside(field: &Field<'_>) -> Option<Operator> {
    field
        .get("operator")
        .and_then(|value| value.as_str())
        .and_then(|name| serde_json::from_value(name.into()).ok())
}

fn is_empty(field: &Field<'_>) -> bool {
    match field.value {
        None => true,
        Some(value) => {
            value.is_null()
                || value.as_str().is_some_and(|text| text.trim().is_empty())
                || value.as_array().is_some_and(<[_]>::is_empty)
        }
    }
}

/// `required`, except for the operators that don't read the attribute.
pub struct AttributeRequired;

impl ValidationRule for AttributeRequired {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let reads_attribute = operator_beside(field).is_none_or(Operator::reads_attribute);
        if reads_attribute && is_empty(field) {
            return Err(field.reject("The attribute field is required."));
        }

        Ok(())
    }

    fn implicit(&self) -> bool {
        true
    }
}

/// `required`, saying what a group operator's select asks for.
pub struct HasValues;

impl ValidationRule for HasValues {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        if !is_empty(field) {
            return Ok(());
        }

        Err(match operator_beside(field).is_some_and(Operator::names_a_group) {
            true => field.reject("Choose a group."),
            false => field.reject("Enter at least one value."),
        })
    }

    fn implicit(&self) -> bool {
        true
    }
}

/// Checks a condition's values against its operator, read from the same list item.
pub struct FitsOperator;

impl ValidationRule for FitsOperator {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        // An unknown operator is the operator field's own error.
        let Some(operator) = operator_beside(field) else {
            return Ok(());
        };

        let values = field.value.and_then(|value| value.as_array()).unwrap_or_default();

        if operator.takes_a_list() && values.len() > 100 {
            return Err(field.reject("Enter at most 100 values."));
        }
        if !operator.takes_a_list() && values.len() != 1 {
            return Err(field.reject("Enter one value."));
        }

        let all_numbers = values
            .iter()
            .all(|value| value.as_str().and_then(evaluation::number).is_some());
        if operator.is_numeric() && !all_numbers {
            return Err(field.reject("Enter a number."));
        }

        if let (Some(kind), Some(key)) = (operator.group_kind(), values[0].as_str()) {
            let group = SavedGroup::query().filter(SavedGroup::key.eq(key)).first().await?;
            match group {
                None => return Err(RuleError::invalid(format!("No saved group has the key {key}."))),
                Some(group) if group.kind != kind => {
                    return Err(field.reject(match kind {
                        GroupKind::Ids => "Choose an ID group.",
                        GroupKind::Conditions => "Choose a condition group.",
                    }));
                }
                Some(_) => {}
            }
        }

        Ok(())
    }
}

pub async fn create(user: Authenticated<User>, flag: Flag, environment: Environment) -> laravel::Result<Page> {
    user.authorize(FlagPolicy::update, &flag).await?;
    let saved_groups = GroupSummary::all().await?;

    Ok(inertia::render(
        "Flags/Rules/Create",
        props! { flag, environment, saved_groups },
    ))
}

/// Adds the rule last in the environment, in the flag's draft.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    flag: Flag,
    environment: Environment,
    Valid(input): Valid<NewTargetingRule>,
) -> laravel::Result<Redirect> {
    let value = served_value(&flag, &input)?;
    let (rollout_percentage, hash_attribute) = input.rollout();
    let conditions = Json(input.conditions.into_iter().map(Condition::from).collect::<Vec<_>>());

    db::transaction(async |_| {
        let draft = revisions::draft(&flag, &user).await?;
        // Adding a rule never turns a flag on: a new row starts off, and an existing one keeps its
        // state.
        let row = FlagEnvironment::first_or_create(
            FlagEnvironment::flag_id.eq(flag.id)
                & FlagEnvironment::flag_revision_id.eq(draft.id)
                & FlagEnvironment::environment_id.eq(environment.id),
            create!(FlagEnvironment { enabled: false, .. }),
        )
        .await?;
        let last = row.targeting_rules().max(TargetingRule::position).await?;

        create!(TargetingRule {
            flag_environment: &row,
            position: last.unwrap_or(0) + 1,
            description: input.description,
            conditions,
            rollout_percentage,
            hash_attribute,
            value,
        })
        .await?;

        Ok(())
    })
    .await?;

    Ok(redirect!(flags::show, &flag))
}

/// Edits the rule as the flag page shows it: the draft's copy when a draft is open. Opens nothing.
pub async fn edit(
    user: Authenticated<User>,
    flag: Flag,
    environment: Environment,
    rule: TargetingRule,
) -> laravel::Result<Page> {
    user.authorize(FlagPolicy::update, &flag).await?;
    let rule = revisions::copy_in(&revisions::current(&flag).await?, &environment, &rule).await?;
    let saved_groups = GroupSummary::all().await?;

    Ok(inertia::render(
        "Flags/Rules/Edit",
        props! { flag, environment, rule, saved_groups },
    ))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    flag: Flag,
    environment: Environment,
    rule: TargetingRule,
    Valid(input): Valid<NewTargetingRule>,
) -> laravel::Result<Redirect> {
    let value = served_value(&flag, &input)?;
    let (rollout_percentage, hash_attribute) = input.rollout();
    let conditions = Json(input.conditions.into_iter().map(Condition::from).collect::<Vec<_>>());

    db::transaction(async |_| {
        let draft = revisions::draft(&flag, &user).await?;
        let mut copy = revisions::copy_in(&draft, &environment, &rule).await?;

        update!(copy {
            description: input.description,
            conditions,
            rollout_percentage,
            hash_attribute,
            value,
        })
        .await?;

        Ok(())
    })
    .await?;

    Ok(redirect!(flags::show, &flag))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    flag: Flag,
    environment: Environment,
    rule: TargetingRule,
) -> laravel::Result<Redirect> {
    user.authorize(FlagPolicy::update, &flag).await?;

    db::transaction(async |_| {
        let draft = revisions::draft(&flag, &user).await?;
        revisions::copy_in(&draft, &environment, &rule).await?.delete().await?;

        Ok(())
    })
    .await?;

    Ok(redirect!(flags::show, &flag))
}

/// The rules hook already checked the value against the flag's type, so this only guards a race.
fn served_value(flag: &Flag, input: &NewTargetingRule) -> laravel::Result<Value> {
    let text = input.value.as_deref().unwrap_or_default();

    let Some(value) = flag.value_type.parse(text) else {
        invalid!(value => format!("The value must be {}.", flag.value_type.expected()));
    };

    Ok(value)
}
