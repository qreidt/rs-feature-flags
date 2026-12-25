use std::collections::HashSet;

use laravel::db::{self, Json};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Serialize;
use serde_json::json;

use crate::actions::audit;
use crate::http::handlers::key_taken;
use crate::models::{Attribute, AttributePolicy, AttributeUse, DataType, User};

/// Each value is one of the choices a rule's value select offers.
const MAX_VALUES: usize = 100;

#[laravel::input]
#[validate(authorize(AttributePolicy::create))]
pub struct NewAttribute {
    // Exactly as apps send it, so upper case and dots are fine; `create` stays free for the
    // form's URL.
    #[validate(
        bail,
        required,
        max_length(64),
        regex(r"\A[A-Za-z_][A-Za-z0-9_.-]*\z").message(
            "The key may only use letters, digits, dashes, underscores and dots, and must start with a letter or underscore."
        ),
        not_one_of(["create"]).message("The key create is reserved."),
        unique(Attribute::key),
    )]
    pub key: String,
    #[validate(required, label = "data type")]
    pub data_type: DataType,
    /// The values textarea's text, one per line. Read for enums only.
    pub enum_values: Option<String>,
    #[validate(max_length(1000))]
    pub description: Option<String>,
    // A browser leaves an unticked switch out of the form.
    #[serde(default)]
    pub identifier: bool,
}

/// The key and the data type are fixed once an attribute exists, so this input has no field for
/// either.
#[laravel::input]
#[validate(authorize(AttributePolicy::update, route("attribute")))]
pub struct EditAttribute {
    pub enum_values: Option<String>,
    #[validate(max_length(1000))]
    pub description: Option<String>,
    #[serde(default)]
    pub identifier: bool,
    /// Sent only by Archive and Unarchive, so saving the form never unarchives.
    pub archived: Option<bool>,
}

/// An attribute as the list shows it, with what names it.
#[derive(Serialize)]
struct AttributeRow {
    #[serde(flatten)]
    attribute: Attribute,
    #[serde(flatten)]
    uses: AttributeUse,
}

/// An enum's values from the textarea, trimmed, without blanks or repeats, in order. Any other
/// type keeps none, whatever was sent.
fn enum_values(data_type: DataType, text: Option<&str>) -> laravel::Result<Vec<String>> {
    if data_type != DataType::Enum {
        return Ok(Vec::new());
    }

    let mut seen = HashSet::new();
    let values: Vec<String> = text
        .unwrap_or_default()
        .lines()
        .map(str::trim)
        .filter(|value| !value.is_empty() && seen.insert(*value))
        .map(str::to_owned)
        .collect();
    if values.is_empty() {
        invalid!(enum_values => "Enter at least one value.");
    }
    if values.len() > MAX_VALUES {
        invalid!(enum_values => "Enter at most 100 values.");
    }
    if values.iter().any(|value| value.chars().count() > 100) {
        invalid!(enum_values => "Each value may have at most 100 characters.");
    }

    Ok(values)
}

/// "1 rule and 2 saved groups".
fn describe(uses: AttributeUse) -> String {
    let count = |n: usize, one: &str, many: &str| format!("{n} {}", if n == 1 { one } else { many });
    let parts: Vec<String> = [
        (uses.rules > 0).then(|| count(uses.rules, "rule", "rules")),
        (uses.groups > 0).then(|| count(uses.groups, "saved group", "saved groups")),
    ]
    .into_iter()
    .flatten()
    .collect();

    parts.join(" and ")
}

pub async fn index() -> laravel::Result<Page> {
    let mut uses = AttributeUse::all().await?;
    let attributes: Vec<AttributeRow> = Attribute::query()
        .order_by(Attribute::key.asc())
        .get()
        .await?
        .into_iter()
        .map(|attribute| {
            let uses = uses.remove(&attribute.key).unwrap_or_default();
            AttributeRow { attribute, uses }
        })
        .collect();

    Ok(inertia::render("Attributes/Index", props! { attributes }))
}

pub async fn create(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(AttributePolicy::create, ()).await?;

    Ok(inertia::render("Attributes/Create", ()))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewAttribute>,
) -> laravel::Result<Redirect> {
    let values = enum_values(input.data_type, input.enum_values.as_deref())?;

    db::transaction(async |_| {
        let attribute = create!(Attribute {
            key: input.key,
            data_type: input.data_type,
            enum_values: Json(values),
            description: input.description,
            identifier: input.identifier,
        })
        .await
        .map_err(key_taken)?;
        audit::record(
            &user,
            "attribute.created",
            &attribute,
            json!({ "data_type": attribute.data_type }),
        )
        .await
    })
    .await?;

    Ok(redirect!(index))
}

/// Every role opens it. Viewers get it read-only.
pub async fn edit(attribute: Attribute) -> laravel::Result<Page> {
    let uses = AttributeUse::of(&attribute.key).await?;

    Ok(inertia::render("Attributes/Edit", props! { attribute, uses }))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut attribute: Attribute,
    Valid(input): Valid<EditAttribute>,
) -> laravel::Result<Redirect> {
    let values = enum_values(attribute.data_type, input.enum_values.as_deref())?;
    let archived = input.archived.unwrap_or(attribute.archived);

    let changes = audit::changes()
        .field("description", &attribute.description, &input.description)
        .field("enum_values", &*attribute.enum_values, &values)
        .field("identifier", &attribute.identifier, &input.identifier);
    let archiving = (archived != attribute.archived).then_some(match archived {
        true => "attribute.archived",
        false => "attribute.unarchived",
    });

    db::transaction(async |_| {
        update!(attribute {
            enum_values: Json(values),
            description: input.description,
            identifier: input.identifier,
            archived,
        })
        .await?;
        if !changes.is_empty() {
            audit::record(&user, "attribute.updated", &attribute, changes.into_value()).await?;
        }
        if let Some(action) = archiving {
            audit::record(&user, action, &attribute, json!({})).await?;
        }

        Ok(())
    })
    .await?;

    Ok(redirect!(index))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, attribute: Attribute) -> laravel::Result<Redirect> {
    user.authorize(AttributePolicy::delete, &attribute).await?;

    let uses = AttributeUse::of(&attribute.key).await?;
    if !uses.is_unused() {
        invalid!(attribute => format!("{} use it. Archive it instead.", describe(uses)));
    }

    db::transaction(async |_| {
        audit::record(&user, "attribute.deleted", &attribute, json!({})).await?;
        attribute.delete().await
    })
    .await?;

    Ok(redirect!(index))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uses_read_as_a_phrase() {
        let uses = |rules, groups| describe(AttributeUse { rules, groups });

        assert_eq!(uses(1, 0), "1 rule");
        assert_eq!(uses(3, 0), "3 rules");
        assert_eq!(uses(0, 1), "1 saved group");
        assert_eq!(uses(1, 2), "1 rule and 2 saved groups");
    }
}
