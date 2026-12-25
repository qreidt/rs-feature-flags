use std::collections::HashSet;

use laravel::db::{self, Json};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::json;

use crate::actions::{audit, webhooks};
use crate::http::handlers::flags::environments::rules::{IsIdentifier, NewCondition};
use crate::http::handlers::key_taken;
use crate::models::{Attribute, Condition, GroupKind, GroupSummary, GroupUse, SavedGroup, SavedGroupPolicy, User};

/// Every payload that uses a group carries all of its IDs.
const MAX_IDS: usize = 10_000;

#[laravel::input]
#[validate(authorize(SavedGroupPolicy::create))]
pub struct NewSavedGroup {
    // The project key's rules, with `create` kept free for the form's URL.
    #[validate(
        bail,
        required,
        max_length(64),
        regex(r"\A[a-z][a-z0-9_.-]*\z").message(
            "The key may only use lowercase letters, digits, dashes, underscores and dots, and must start with a letter."
        ),
        not_one_of(["create"]).message("The key create is reserved."),
        unique(SavedGroup::key),
    )]
    pub key: String,
    #[validate(required, max_length(100))]
    pub name: String,
    #[validate(max_length(1000))]
    pub description: Option<String>,
    #[validate(required, label = "kind")]
    pub kind: GroupKind,
    #[validate(
        bail,
        required_if(kind, "ids"),
        label = "attribute",
        max_length(64),
        regex(r"\A[A-Za-z_][A-Za-z0-9_.-]*\z").message(
            "The attribute may only use letters, digits, dashes, underscores and dots, and must start with a letter or underscore."
        ),
        IsIdentifier,
    )]
    pub attribute: Option<String>,
    /// The ID box's text: one per line or separated by commas.
    pub ids: Option<String>,
    #[validate(max_items(20))]
    pub conditions: Option<Vec<NewCondition>>,
}

/// The key and the kind are fixed once a group exists, so this input has no field for either.
#[laravel::input]
#[validate(authorize(SavedGroupPolicy::update, route("saved_group")))]
pub struct EditSavedGroup {
    #[validate(required, max_length(100))]
    pub name: String,
    #[validate(max_length(1000))]
    pub description: Option<String>,
    #[validate(
        bail,
        label = "attribute",
        max_length(64),
        regex(r"\A[A-Za-z_][A-Za-z0-9_.-]*\z").message(
            "The attribute may only use letters, digits, dashes, underscores and dots, and must start with a letter or underscore."
        ),
        IsIdentifier,
    )]
    pub attribute: Option<String>,
    pub ids: Option<String>,
    #[validate(max_items(20))]
    pub conditions: Option<Vec<NewCondition>>,
}

/// What a group of `kind` keeps. The other kind's list stays empty.
struct Members {
    attribute: String,
    ids: Vec<String>,
    conditions: Vec<Condition>,
}

fn members(
    kind: GroupKind,
    attribute: Option<String>,
    ids: Option<String>,
    conditions: Option<Vec<NewCondition>>,
) -> laravel::Result<Members> {
    match kind {
        GroupKind::Ids => {
            let Some(attribute) = attribute.filter(|attribute| !attribute.trim().is_empty()) else {
                invalid!(attribute => "The attribute field is required.");
            };
            let ids = ids_from_text(ids.as_deref().unwrap_or_default());
            if ids.is_empty() {
                invalid!(ids => "Enter at least one ID.");
            }
            if ids.len() > MAX_IDS {
                invalid!(ids => format!("Enter at most 10,000 IDs. This list has {}.", thousands(ids.len())));
            }
            if ids.iter().any(|id| id.chars().count() > 255) {
                invalid!(ids => "Each ID may have at most 255 characters.");
            }

            Ok(Members {
                attribute,
                ids,
                conditions: Vec::new(),
            })
        }
        GroupKind::Conditions => {
            let conditions: Vec<Condition> = conditions
                .unwrap_or_default()
                .into_iter()
                .map(Condition::from)
                .collect();
            // None would match everyone.
            if conditions.is_empty() {
                invalid!(conditions => "Add at least one condition.");
            }
            if conditions.iter().any(|condition| condition.operator.names_a_group()) {
                invalid!(conditions => "A group's conditions can't use another group.");
            }

            Ok(Members {
                attribute: "id".to_owned(),
                ids: Vec::new(),
                conditions,
            })
        }
    }
}

/// Splits on lines and commas, trims, and drops blanks and repeats, keeping the first of each.
fn ids_from_text(text: &str) -> Vec<String> {
    let mut seen = HashSet::new();

    text.split(['\n', ','])
        .map(str::trim)
        .filter(|id| !id.is_empty() && seen.insert(*id))
        .map(str::to_owned)
        .collect()
}

/// 10001 as "10,001".
fn thousands(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }

    out
}

pub async fn index() -> laravel::Result<Page> {
    let groups = GroupSummary::all().await?;

    Ok(inertia::render("SavedGroups/Index", props! { groups }))
}

pub async fn create(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(SavedGroupPolicy::create, ()).await?;

    let attributes = Attribute::schema().await?;

    Ok(inertia::render("SavedGroups/Create", props! { attributes }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewSavedGroup>,
) -> laravel::Result<Redirect> {
    let members = members(input.kind, input.attribute, input.ids, input.conditions)?;

    db::transaction(async |_| {
        let group = create!(SavedGroup {
            key: input.key,
            name: input.name,
            description: input.description,
            kind: input.kind,
            attribute: members.attribute,
            ids: Json(members.ids),
            conditions: Json(members.conditions),
        })
        .await
        .map_err(key_taken)?;
        audit::record(&user, "saved_group.created", &group, json!({ "kind": group.kind })).await?;
        webhooks::group_changed(&group, "created").await
    })
    .await?;

    Ok(redirect!(index))
}

/// Every role opens it. Viewers get it read-only.
pub async fn edit(group: SavedGroup) -> laravel::Result<Page> {
    let uses = group.uses().await?;

    let attributes = Attribute::schema().await?;

    Ok(inertia::render("SavedGroups/Edit", props! { group, uses, attributes }))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut group: SavedGroup,
    Valid(input): Valid<EditSavedGroup>,
) -> laravel::Result<Redirect> {
    let members = members(group.kind, input.attribute, input.ids, input.conditions)?;

    let mut changes = audit::changes()
        .field("name", &group.name, &input.name)
        .field("description", &group.description, &input.description)
        .field("attribute", &group.attribute, &members.attribute)
        .field("conditions", &*group.conditions, &members.conditions);
    // Counts rather than two lists of up to 10,000.
    if *group.ids != members.ids {
        let before: HashSet<&String> = group.ids.iter().collect();
        let after: HashSet<&String> = members.ids.iter().collect();
        changes = changes.insert(
            "ids",
            json!({
                "added": after.difference(&before).count(),
                "removed": before.difference(&after).count(),
            }),
        );
    }

    db::transaction(async |_| {
        update!(group {
            name: input.name,
            description: input.description,
            attribute: members.attribute,
            ids: Json(members.ids),
            conditions: Json(members.conditions),
        })
        .await?;
        if !changes.is_empty() {
            audit::record(&user, "saved_group.updated", &group, changes.into_value()).await?;
            webhooks::group_changed(&group, "updated").await?;
        }

        Ok(())
    })
    .await?;

    Ok(redirect!(index))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, group: SavedGroup) -> laravel::Result<Redirect> {
    user.authorize(SavedGroupPolicy::delete, &group).await?;

    let uses = group.uses().await?;
    if !uses.is_empty() {
        let uses: Vec<String> = uses.iter().map(GroupUse::describe).collect();
        invalid!(saved_group => format!("Remove the rules that use it first: {}.", uses.join("; ")));
    }

    db::transaction(async |_| {
        audit::record(&user, "saved_group.deleted", &group, json!({})).await?;
        webhooks::group_changed(&group, "deleted").await?;
        group.delete().await
    })
    .await?;

    Ok(redirect!(index))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_split_trimmed_and_kept_once() {
        assert_eq!(ids_from_text(" a\nb, c\r\n\nb ,d,,\n a "), ["a", "b", "c", "d"]);
        assert!(ids_from_text(" \n , ").is_empty());
    }

    #[test]
    fn counts_read_with_thousands_separators() {
        assert_eq!(thousands(7), "7");
        assert_eq!(thousands(999), "999");
        assert_eq!(thousands(1_204), "1,204");
        assert_eq!(thousands(10_001), "10,001");
        assert_eq!(thousands(1_000_000), "1,000,000");
    }
}
