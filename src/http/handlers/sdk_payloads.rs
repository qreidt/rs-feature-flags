use laravel::prelude::*;

use crate::actions::flag_definitions;
use crate::evaluation::Payload;
use crate::models::SdkConnection;

pub async fn show(mut connection: SdkConnection) -> laravel::Result<Json<Payload>> {
    connection.load(SdkConnection::environment).await?;
    let environment = &connection.environment;

    Ok(Json(Payload {
        environment: environment.key.clone(),
        features: flag_definitions::for_environment(environment).await?,
    }))
}
