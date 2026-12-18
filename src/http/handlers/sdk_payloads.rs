use laravel::cache;
use laravel::prelude::*;
use sha2::{Digest, Sha256};

use crate::actions::flag_definitions;
use crate::actions::reader_usage::ReaderId;
use crate::evaluation::Payload;
use crate::listeners::sdk_payloads;
use crate::models::SdkConnection;

/// The connection is looked up on every request, outside the cache, so a deleted key stops at once.
pub async fn show(mut connection: SdkConnection) -> laravel::Result<Json<Payload>> {
    ReaderId::SdkConnection(connection.id).name();
    let version = sdk_payloads::version().await?;

    Ok(Json(payload(&mut connection, version).await?))
}

/// The connection's payload as of `version`, from the cache when another request built it.
pub async fn payload(connection: &mut SdkConnection, version: i64) -> laravel::Result<Payload> {
    connection.load(SdkConnection::environment).await?;
    let environment = &connection.environment;
    let project = connection.project_id.map_or("all".to_owned(), |id| id.to_string());
    let key = format!("sdk:payload:{}:{project}:{version}", environment.id);

    cache::remember(&key, 1.hour(), async || {
        let features = flag_definitions::for_environment(environment, connection.project_id).await?;
        let saved_groups = flag_definitions::saved_groups(features.values()).await?;

        Ok(Payload {
            environment: environment.key.clone(),
            features,
            saved_groups,
        })
    })
    .await
}

/// The ETag that `CacheHeaders::etag` gives the payload's response, so a stream can name the
/// payload an app should hold.
pub fn etag(payload: &Payload) -> laravel::Result<String> {
    let body = serde_json::to_vec(payload)?;

    Ok(format!("\"{}\"", hex::encode(&Sha256::digest(&body)[..16])))
}
