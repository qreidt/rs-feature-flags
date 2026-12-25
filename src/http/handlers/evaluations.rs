use std::collections::BTreeMap;

use laravel::prelude::*;
use serde::Serialize;
use serde_json::{Map, Value};

use crate::actions::payloads::Payloads;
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

/// Evaluates from the payload that apps read. Saves and logs nothing, as the flag page's test doesn't: the attributes
/// come in the body.
pub async fn store(
    Authenticated(key): Authenticated<ApiKey>,
    payloads: Inject<Payloads>,
    Valid(input): Valid<EvaluateFlags>,
) -> laravel::Result<Json<Evaluations>> {
    ReaderId::ApiKey(key.id).name();
    let served = payloads.current(key.environment_id, key.project_id).await?;
    let payload = &served.payload;
    let attributes = input.attributes.unwrap_or_default();

    let features = payload
        .features
        .iter()
        .map(|(flag, definition)| {
            let evaluation = evaluate(definition, &attributes, &payload.saved_groups);
            (flag.clone(), evaluation)
        })
        .collect();

    Ok(Json(Evaluations {
        environment: payload.environment.clone(),
        features,
    }))
}
