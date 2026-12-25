mod evaluation_slots;
mod handle_inertia_requests;
mod reader_usage;

use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use evaluation_slots::{EvaluationSlots, limit_evaluations};
pub use handle_inertia_requests::HandleInertiaRequests;
pub use reader_usage::count_reader_usage;

#[middleware]
pub async fn example_middleware(request: Request, next: Next) -> Response {
    next.run(request).await
}
