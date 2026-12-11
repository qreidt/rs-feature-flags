use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::json;

use crate::models::{
    ApiKeyPolicy, AttributePolicy, EnvironmentPolicy, FlagPolicy, ProjectPolicy, SavedGroupPolicy, SdkConnectionPolicy,
    User, UserPolicy, WebhookPolicy,
};

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;

        Ok(props! {
            name => laravel::config().app.name.clone(),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
            auth => json!({
                "user": user.map(|user| json!({
                    "id": user.id,
                    "name": user.name,
                    "email": user.email,
                    "role": user.role,
                })),
                // From the policies rather than the role, so pages can't drift from what the
                // server allows. A hidden button is a courtesy: every write checks again.
                "can": {
                    "manage_flags": request.can(FlagPolicy::create, ()).await?,
                    "manage_environments": request.can(EnvironmentPolicy::create, ()).await?,
                    "manage_sdk_connections": request.can(SdkConnectionPolicy::create, ()).await?,
                    "manage_api_keys": request.can(ApiKeyPolicy::create, ()).await?,
                    "manage_users": request.can(UserPolicy::view_any, ()).await?,
                    "manage_projects": request.can(ProjectPolicy::create, ()).await?,
                    "manage_saved_groups": request.can(SavedGroupPolicy::create, ()).await?,
                    "manage_attributes": request.can(AttributePolicy::create, ()).await?,
                    "manage_webhooks": request.can(WebhookPolicy::view_any, ()).await?,
                },
            }),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }

    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }
}
