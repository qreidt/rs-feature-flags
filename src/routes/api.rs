use laravel::auth::Authenticate;
use laravel::prelude::*;
use serde_json::json;

use crate::http::guards::ApiKeys;
use crate::http::handlers::{evaluations, sdk_payloads, sdk_streams};
use crate::http::middleware::count_reader_usage;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route
        .get("/sdk/{sdk_connection:client_key}", sdk_payloads::show)
        .middleware(count_reader_usage);
    route.get("/sdk/{sdk_connection:client_key}/stream", sdk_streams::show);

    // Routes in the `api` group always answer in JSON, so a rejected key is a JSON 401 rather
    // than a redirect to the login page, whatever the client's `Accept` header says.
    route.middleware(Authenticate::via::<ApiKeys>()).group(|route| {
        route
            .post("/evaluations", evaluations::store)
            .middleware(count_reader_usage);
    });
}
