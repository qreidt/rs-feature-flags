use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::actions::reader_usage::{ReaderId, UsageCounts};

/// Counts the request against the reader its handler named. It runs outside `CacheHeaders`, so
/// it sees the 304 an app gets when it already holds the payload.
#[middleware]
pub async fn count_reader_usage(
    counts: Inject<UsageCounts>,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    let response = next.run(request).await;
    if let Some(reader) = ReaderId::named() {
        counts.record(reader, response.status() == StatusCode::NOT_MODIFIED)?;
    }

    Ok(response)
}
