use laravel::cache;
use laravel::prelude::*;

use crate::actions::flag_definitions;
use crate::evaluation::Payload;
use crate::listeners::sdk_payloads;
use crate::models::SdkConnection;

/// The connection is looked up on every request, outside the cache, so a deleted key stops at once.
pub async fn show(mut connection: SdkConnection) -> laravel::Result<Json<Payload>> {
    connection.load(SdkConnection::environment).await?;
    let environment = &connection.environment;
    let project = connection.project_id.map_or("all".to_owned(), |id| id.to_string());
    let key = format!(
        "sdk:payload:{}:{project}:{}",
        environment.id,
        sdk_payloads::version().await?
    );

    let payload = cache::remember(&key, 1.hour(), async || {
        let features = flag_definitions::for_environment(environment, connection.project_id).await?;
        let saved_groups = flag_definitions::saved_groups(features.values()).await?;

        Ok(Payload {
            environment: environment.key.clone(),
            features,
            saved_groups,
        })
    })
    .await?;

    Ok(Json(payload))
}
