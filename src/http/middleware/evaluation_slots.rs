use laravel::container::singleton;
use laravel::http::{Next, middleware};
use laravel::prelude::*;
use serde_json::json;
use tokio::sync::Semaphore;

/// The evaluations this process may still start.
pub struct EvaluationSlots(pub Semaphore);

#[singleton]
async fn evaluation_slots() -> laravel::Result<EvaluationSlots> {
    Ok(EvaluationSlots(Semaphore::new(100)))
}

/// Refuses an evaluation while as many run as this process can answer in time. Otherwise the ones that wait would fill
/// its memory during a peak.
#[middleware]
pub async fn limit_evaluations(slots: Inject<EvaluationSlots>, request: Request, next: Next) -> Response {
    let Ok(_slot) = slots.0.try_acquire() else {
        // Not an error, since Laravel would log each one, and a peak can bring hundreds a second.
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            [("retry-after", "1")],
            Json(json!({ "message": "Too many evaluations are running. Try again in a second." })),
        )
            .into_response();
    };

    next.run(request).await
}
