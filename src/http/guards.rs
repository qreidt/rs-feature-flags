use laravel::auth::RequestGuard;
use laravel::container::singleton;
use laravel::prelude::*;

use crate::models::ApiKey;

/// Authenticates a backend by its API key's secret. Only the `Authorization: Bearer` header
/// counts, so a secret never has to sit in a URL, where access logs would keep it.
#[singleton]
pub struct ApiKeys;

impl RequestGuard for ApiKeys {
    type User = ApiKey;

    async fn user(&self, request: &mut Request) -> laravel::Result<Option<ApiKey>> {
        let Some(secret) = request.bearer_token() else {
            return Ok(None);
        };

        ApiKey::find_by_secret(secret).await
    }
}
