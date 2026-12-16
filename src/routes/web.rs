use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{
    api_keys, attributes, audit_events, dashboard, environments, flags, invitation_acceptances, invitations, projects,
    saved_groups, sdk_connections, session, users, webhooks,
};

pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", session::create);
        route.post("/login", session::store);
        // `{invitation}` holds the link's token here. The router allows one parameter name per
        // position, and `DELETE /invitations/{invitation}` takes the id.
        route.get("/invitations/{invitation}", invitation_acceptances::create);
        route.post("/invitations/{invitation}", invitation_acceptances::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/", async || redirect!(dashboard::show));
        route.get("/dashboard", dashboard::show);
        route.get("/flags", flags::index);
        route.post("/flags", flags::store);
        route.get("/flags/create", flags::create);
        route.get("/flags/{flag}", flags::show);
        route.get("/flags/{flag}/edit", flags::edit);
        route.put("/flags/{flag}", flags::update);
        route.delete("/flags/{flag}", flags::destroy);
        route.put("/flags/{flag}/default-value", flags::default_value::update);
        route.get("/flags/{flag}/draft", flags::draft::show);
        route.get("/flags/{flag}/evaluations/create", flags::evaluations::create);
        route.post("/flags/{flag}/evaluations", flags::evaluations::store);
        route.get("/flags/{flag}/revisions", flags::revisions::index);
        // Bound by number, which the custom key scopes to the flag.
        route.get("/flags/{flag}/revisions/{flag_revision:number}", flags::revisions::show);
        route.delete(
            "/flags/{flag}/revisions/{flag_revision:number}",
            flags::revisions::destroy,
        );
        route.post(
            "/flags/{flag}/revisions/{flag_revision:number}/publications",
            flags::revisions::publications::store,
        );
        route.post(
            "/flags/{flag}/revisions/{flag_revision:number}/restorations",
            flags::revisions::restorations::store,
        );
        route.put("/flags/{flag}/environments/{environment}", flags::environments::update);
        route.get(
            "/flags/{flag}/environments/{environment}/rules/create",
            flags::environments::rules::create,
        );
        route.post(
            "/flags/{flag}/environments/{environment}/rules",
            flags::environments::rules::store,
        );
        route.get(
            "/flags/{flag}/environments/{environment}/rules/{targeting_rule}/edit",
            flags::environments::rules::edit,
        );
        route.put(
            "/flags/{flag}/environments/{environment}/rules/{targeting_rule}",
            flags::environments::rules::update,
        );
        route.delete(
            "/flags/{flag}/environments/{environment}/rules/{targeting_rule}",
            flags::environments::rules::destroy,
        );
        route.put(
            "/flags/{flag}/environments/{environment}/rules/{targeting_rule}/position",
            flags::environments::rules::position::update,
        );
        route.put(
            "/flags/{flag}/environments/{environment}/rules/{targeting_rule}/rollout",
            flags::environments::rules::rollout::update,
        );
        route.get("/projects", projects::index);
        route.post("/projects", projects::store);
        route.get("/projects/create", projects::create);
        route.get("/projects/{project}/edit", projects::edit);
        route.put("/projects/{project}", projects::update);
        route.delete("/projects/{project}", projects::destroy);
        route.get("/saved-groups", saved_groups::index);
        route.post("/saved-groups", saved_groups::store);
        route.get("/saved-groups/create", saved_groups::create);
        route.get("/saved-groups/{saved_group}/edit", saved_groups::edit);
        route.put("/saved-groups/{saved_group}", saved_groups::update);
        route.delete("/saved-groups/{saved_group}", saved_groups::destroy);
        route.get("/attributes", attributes::index);
        route.post("/attributes", attributes::store);
        route.get("/attributes/create", attributes::create);
        route.get("/attributes/{attribute}/edit", attributes::edit);
        route.put("/attributes/{attribute}", attributes::update);
        route.delete("/attributes/{attribute}", attributes::destroy);
        route.get("/environments", environments::index);
        route.post("/environments", environments::store);
        route.get("/environments/create", environments::create);
        route.get("/environments/{environment}/edit", environments::edit);
        route.put("/environments/{environment}", environments::update);
        route.delete("/environments/{environment}", environments::destroy);
        route.get("/sdk-connections", sdk_connections::index);
        route.post("/sdk-connections", sdk_connections::store);
        route.get("/sdk-connections/create", sdk_connections::create);
        route.get("/sdk-connections/{sdk_connection}", sdk_connections::show);
        route.get("/sdk-connections/{sdk_connection}/edit", sdk_connections::edit);
        route.put("/sdk-connections/{sdk_connection}", sdk_connections::update);
        route.delete("/sdk-connections/{sdk_connection}", sdk_connections::destroy);
        route.get("/api-keys", api_keys::index);
        route.post("/api-keys", api_keys::store);
        route.get("/api-keys/create", api_keys::create);
        route.delete("/api-keys/{api_key}", api_keys::destroy);
        route.get("/webhooks", webhooks::index);
        route.post("/webhooks", webhooks::store);
        route.get("/webhooks/create", webhooks::create);
        route.get("/webhooks/{webhook}", webhooks::show);
        route.get("/webhooks/{webhook}/edit", webhooks::edit);
        route.put("/webhooks/{webhook}", webhooks::update);
        route.delete("/webhooks/{webhook}", webhooks::destroy);
        route.put("/webhooks/{webhook}/secret", webhooks::secrets::update);
        route.post("/webhooks/{webhook}/pings", webhooks::pings::store);
        route.get("/audit-log", audit_events::index);
        route.get("/users", users::index);
        route.put("/users/{user}", users::update);
        route.delete("/users/{user}", users::destroy);
        route.get("/invitations/create", invitations::create);
        route.post("/invitations", invitations::store);
        route.delete("/invitations/{invitation}", invitations::destroy);
        route.post("/logout", session::destroy);
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
