use std::collections::BTreeMap;

use laravel::prelude::*;
use serde::Serialize;
use serde_json::{Map, Value};

use crate::actions::flag_definitions;
use crate::actions::reader_usage::ReaderId;
use crate::evaluation::{Evaluation, evaluate};
use crate::models::ApiKey;

/// The guard has authenticated the key already, so anyone it lets through may send this.
#[laravel::input]
#[validate(anyone)]
pub struct EvaluateFlags {
    pub attributes: Option<Map<String, Value>>,
}

/// Every flag in the key's environment, or in its project there, sorted by key as the SDK payload is. An off flag is in
/// it too, with no value, so a backend can tell it from a flag that doesn't exist.
#[derive(Serialize)]
pub struct Evaluations {
    environment: String,
    features: BTreeMap<String, Evaluation>,
}

/// Saves and logs nothing, as the flag page's test doesn't: the attributes come in the body.
pub async fn store(
    Authenticated(mut key): Authenticated<ApiKey>,
    Valid(input): Valid<EvaluateFlags>,
) -> laravel::Result<Json<Evaluations>> {
    ReaderId::ApiKey(key.id).name();
    key.load(ApiKey::environment).await?;
    let attributes = input.attributes.unwrap_or_default();

    let definitions = flag_definitions::for_environment(&key.environment, key.project_id).await?;
    let groups = flag_definitions::saved_groups(definitions.values()).await?;
    let features = definitions
        .into_iter()
        .map(|(flag, definition)| {
            let evaluation = evaluate(&definition, &attributes, &groups);
            (flag, evaluation)
        })
        .collect();

    Ok(Json(Evaluations {
        environment: key.environment.key.clone(),
        features,
    }))
}
