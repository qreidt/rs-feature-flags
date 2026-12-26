use laravel::foundation::ApplicationBuilder;
use laravel::inertia::props;
use laravel::prelude::*;
use laravel::{Application, inertia, model};
use serde_json::json;

use crate::actions::{open_streams, reader_usage};
use crate::http::handlers::invitation_acceptances::NoLongerValid;
use crate::http::middleware::{HandleInertiaRequests, example_middleware};
use crate::listeners::sdk_payloads;
use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_ticks(|ticks, _| {
            ticks
                .every(1.seconds(), sdk_payloads::watch)
                .name("watch-sdk-payloads")
                .immediately()
                .when(|host| host.is_server());
            ticks
                .every(10.seconds(), reader_usage::flush)
                .name("flush-reader-usage")
                .when(|host| host.is_server())
                .run_on_shutdown();
            ticks
                .every(10.seconds(), open_streams::record)
                .name("record-open-streams")
                .when(|host| host.is_server());
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests))
                    .append(example_middleware);
            });
        })
        .with_errors(|errors, _| {
            // A flag page's test attributes can hold user ids or emails.
            errors.dont_flash(["attributes"]);

            // HTML error pages show only "Not Found" for a 404; this one tells the invitee what to do.
            errors.render(|error: &NoLongerValid, request, status| {
                if request.wants_json() {
                    return None;
                }
                let error = json!({ "status": status.as_u16(), "message": error.to_string() });
                let page = request.inertia()?.render("Error", props! { "error" => error });

                Some((status, page).into_response())
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
