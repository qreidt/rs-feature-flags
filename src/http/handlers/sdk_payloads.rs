use laravel::prelude::*;

use crate::actions::payloads::Payloads;
use crate::actions::reader_usage::ReaderId;
use crate::actions::readers::Readers;

/// `?groups={version}`, from an app that has the saved groups of that version.
#[laravel::query]
pub struct HeldGroups {
    pub groups: Option<String>,
}

/// The answer to `If-None-Match` is worked out here because `CacheHeaders` would hash the body on every request.
pub async fn show(
    Params(client_key): Params<String>,
    Query(held): Query<HeldGroups>,
    readers: Inject<Readers>,
    payloads: Inject<Payloads>,
    request: Request,
) -> laravel::Result<Response> {
    let connection = readers.connection(&client_key).await?;
    ReaderId::SdkConnection(connection.id).name();
    let (environment_id, project_id) = (connection.environment_id, connection.project_id);
    let payload = if request.header("cache-control").is_some_and(refuses_stored) {
        payloads.current(environment_id, project_id).await?
    } else {
        payloads.ready(environment_id, project_id).await?
    };

    let body = payload.body(held.groups.as_deref());
    let unchanged = request
        .header("if-none-match")
        .is_some_and(|etags| names(etags, &payload.etag));
    let response = if unchanged {
        StatusCode::NOT_MODIFIED.into_response()
    } else if request.header("accept-encoding").is_some_and(takes_gzip) {
        let headers = [("content-type", "application/json"), ("content-encoding", "gzip")];

        (headers, body.gzip.clone()).into_response()
    } else {
        ([("content-type", "application/json")], body.json.clone()).into_response()
    };

    Ok(response
        .with_header("etag", &payload.etag)
        .with_header("vary", "accept-encoding")
        .with_header("cache-control", "public, max-age=30"))
}

/// Whether a `Cache-Control` value refuses a stored answer. The SDK's does when a stream has told it of a change, which
/// this process may not have noticed yet.
fn refuses_stored(directives: &str) -> bool {
    directives
        .to_ascii_lowercase()
        .split(',')
        .any(|each| matches!(each.trim(), "no-cache" | "max-age=0"))
}

/// Whether an `If-None-Match` value names the ETag, with or without the `W/` that marks it weak.
fn names(etags: &str, etag: &str) -> bool {
    let etag = etag.trim_start_matches("W/");

    etags
        .split(',')
        .map(|each| each.trim().trim_start_matches("W/"))
        .any(|each| each == "*" || each == etag)
}

/// Whether an `Accept-Encoding` value allows gzip. A `*` stands for what the value doesn't name, and
/// `q=0` refuses it.
fn takes_gzip(accepted: &str) -> bool {
    let accepted = accepted.to_ascii_lowercase();
    let weight = |encoding: &str| {
        accepted.split(',').find_map(|each| {
            let (name, q) = each.split_once(';').unwrap_or((each, "q=1"));

            (name.trim() == encoding).then(|| q.trim().trim_start_matches("q=").parse().unwrap_or(0.0))
        })
    };

    weight("gzip").or_else(|| weight("*")).is_some_and(|q: f32| q > 0.0)
}
