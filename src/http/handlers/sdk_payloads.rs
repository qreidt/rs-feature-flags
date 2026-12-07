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
    let key = format!("sdk:payload:{}:{}", environment.id, sdk_payloads::version().await?);

    let payload = cache::remember(&key, 1.hour(), async || {
        Ok(Payload {
            environment: environment.key.clone(),
            features: flag_definitions::for_environment(environment).await?,
        })
    })
    .await?;

    Ok(Json(payload))
}
