use laravel::prelude::*;

use crate::actions::payloads::Payloads;
use crate::actions::reader_usage::ReaderId;
use crate::models::SdkConnection;

/// The connection is looked up on every request, so a deleted key stops at once. The answer to
/// `If-None-Match` is worked out here because `CacheHeaders` would hash the body on every request.
pub async fn show(
    connection: SdkConnection,
    payloads: Inject<Payloads>,
    request: Request,
) -> laravel::Result<Response> {
    ReaderId::SdkConnection(connection.id).name();
    let payload = payloads
        .current(connection.environment_id, connection.project_id)
        .await?;

    let held = request
        .header("if-none-match")
        .is_some_and(|etags| names(etags, &payload.etag));
    let response = if held {
        StatusCode::NOT_MODIFIED.into_response()
    } else {
        ([("content-type", "application/json")], payload.json.clone()).into_response()
    };

    Ok(response
        .with_header("etag", &payload.etag)
        .with_header("cache-control", "public, max-age=30"))
}

/// Whether an `If-None-Match` value names the ETag. A proxy may have marked it weak.
fn names(etags: &str, etag: &str) -> bool {
    etags
        .split(',')
        .map(|each| each.trim().trim_start_matches("W/"))
        .any(|each| each == "*" || each == etag)
}
