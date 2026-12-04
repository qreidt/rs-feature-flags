use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{dashboard, session};

pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", session::create);
        route.post("/login", session::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/", async || redirect!(dashboard::show));
        route.get("/dashboard", dashboard::show);
        route.post("/logout", session::destroy);
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
