use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::{Field, RuleError, ValidationRule, invalid};
use serde::Serialize;
use serde_json::{Map, Value};

use crate::actions::flag_definitions::{definition, saved_groups};
use crate::actions::revisions;
use crate::evaluation::{self, Evaluation};
use crate::http::handlers::flags::{self, RevisionView};
use crate::models::{Attribute, Environment, Flag, FlagRevision};

const NOT_AN_OBJECT: &str = r#"Enter a JSON object, such as {"country": "BR"}."#;

#[laravel::input]
#[validate(authenticated)]
pub struct EvaluateFlag {
    #[validate(bail, required, max_length(10_000), JsonObject)]
    pub attributes: Option<String>,
    /// The number of the revision the page shows. Without one, the live revision.
    pub revision: Option<i32>,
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

/// The Test tab, on the revision the Overview shows: the draft, or the live one.
pub async fn create(flag: Flag, Query(view): Query<RevisionView>) -> laravel::Result<Page> {
    let heads = revisions::heads(&flag).await?;
    let header = flags::header(&flag, &heads).await?.viewing(&view);
    let revision = match heads.draft {
        Some(draft) if !header.viewing_live => draft,
        _ => heads.live,
    };
    let environments = Environment::query().order_by(Environment::id.asc()).get().await?;
    let attributes = Attribute::schema().await?;

    Ok(inertia::render(
        "Flags/Evaluations/Create",
        props! { flag, header, revision, environments, attributes },
    ))
}

/// Saves nothing. The attributes come in the body, so they stay out of the URL and the logs. It
/// evaluates the revision the page shows, and goes back to it.
pub async fn store(flag: Flag, Valid(input): Valid<EvaluateFlag>) -> laravel::Result<Redirect> {
    let Ok(attributes) = serde_json::from_str::<Map<String, Value>>(input.attributes.as_deref().unwrap_or_default())
    else {
        invalid!(attributes => NOT_AN_OBJECT);
    };

    let id = match input.revision {
        Some(number) => {
            flag.revisions()
                .filter(FlagRevision::number.eq(number))
                .first_or_fail()
                .await?
                .id
        }
        None => flag.live_revision_id()?,
    };
    let revision = FlagRevision::find_with_rows(id).await?;
    let environments = Environment::query().order_by(Environment::id.asc()).get().await?;

    let definitions: Vec<_> = environments
        .iter()
        .map(|environment| {
            let row = revision
                .flag_environments
                .iter()
                .find(|row| row.environment_id == environment.id);

            (environment.id, definition(&flag.key, &revision.default_value, row))
        })
        .collect();
    let groups = saved_groups(definitions.iter().map(|(_, definition)| definition)).await?;

    let evaluations: Vec<_> = definitions
        .iter()
        .map(|(environment_id, definition)| EnvironmentEvaluation {
            environment_id: *environment_id,
            evaluation: evaluation::evaluate(definition, &attributes, &groups),
        })
        .collect();

    inertia::flash("evaluations", evaluations)?;

    let back = redirect!(create, &flag);
    let draft = revisions::open_draft(&flag).await?;
    Ok(if draft.is_some_and(|draft| draft.id != revision.id) {
        back.with_query([("view", "live")])
    } else {
        back
    })
}
