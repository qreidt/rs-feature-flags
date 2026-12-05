use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::{Field, RuleError, ValidationRule, invalid};

use crate::models::{Flag, ValueType};

#[laravel::input(fills = Flag)]
#[validate(authenticated)]
pub struct NewFlag {
    #[validate(
        bail,
        required,
        max_length(64),
        regex(r"\A[a-z][a-z0-9_.-]*\z").message(
            "The key may only use lowercase letters, digits, dashes, underscores and dots, and must start with a letter."
        ),
        not_one_of("create").message("The key create is reserved."),
        unique(Flag::key),
    )]
    pub key: String,
    #[validate(required)]
    pub value_type: ValueType,
    #[validate(max_length(1000))]
    pub description: Option<String>,
    #[fill(skip)]
    #[validate(FitsValueType(None))]
    pub default_value: Option<String>,
}

/// Checks a default value against a flag type: the one given, or else the request's `value_type`.
pub struct FitsValueType(pub Option<ValueType>);

impl ValidationRule for FitsValueType {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let requested = || {
            let name = field.get("value_type")?.as_str()?.to_owned();
            serde_json::from_value::<ValueType>(name.into()).ok()
        };

        // An unknown type is the `value_type` field's own error.
        let Some(value_type) = self.0.or_else(requested) else {
            return Ok(());
        };

        let text = field.value.and_then(|value| value.as_str()).unwrap_or_default();

        match value_type.parse(text) {
            Some(_) => Ok(()),
            None => Err(field.reject(format!("The default value must be {}.", value_type.expected()))),
        }
    }
}

pub async fn index() -> laravel::Result<Page> {
    let flags = Flag::query()
        .order_by(Flag::updated_at.desc())
        .order_by(Flag::id.desc())
        .paginate(50)
        .await?;

    Ok(inertia::render("Flags/Index", props! { flags }))
}

pub async fn create() -> Page {
    inertia::render("Flags/Create", ())
}

pub async fn store(Valid(input): Valid<NewFlag>) -> laravel::Result<Redirect> {
    let text = input.default_value.as_deref().unwrap_or_default();

    let Some(default_value) = input.value_type.parse(text) else {
        invalid!(default_value => format!("The default value must be {}.", input.value_type.expected()));
    };

    let flag = create!(Flag {
        default_value,
        ..&input
    })
    .await?;

    Ok(redirect!(show, &flag))
}

pub async fn show(flag: Flag) -> Page {
    inertia::render("Flags/Show", props! { flag })
}
