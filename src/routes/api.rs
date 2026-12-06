use laravel::http::middleware::CacheHeaders;
use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::sdk_payloads;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route
        .get("/sdk/{sdk_connection:client_key}", sdk_payloads::show)
        .middleware(CacheHeaders::new().public().max_age(30.seconds()).etag());

    route.fallback(async || laravel::abort(404));
}
