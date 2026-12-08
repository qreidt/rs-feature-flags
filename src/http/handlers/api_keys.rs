use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::models::{ApiKey, ApiKeyPolicy, Environment, User};

/// No `fills`: `ApiKey::issue` makes the row, with a secret the form never sees.
#[laravel::input]
#[validate(authorize(ApiKeyPolicy::create))]
pub struct NewApiKey {
    #[validate(required, max_length(100))]
    pub name: String,
    #[validate(required, exists(Environment::id), label = "environment")]
    pub environment_id: u64,
}

/// Flashed to the list once, right after the key is issued: the only time its secret leaves the
/// server.
#[derive(Serialize)]
struct IssuedKey {
    name: String,
    secret: String,
}

pub async fn index() -> laravel::Result<Page> {
    let keys = ApiKey::query()
        .with(ApiKey::environment)
        .order_by(ApiKey::id.desc())
        .get()
        .await?;

    // The callout's curl call is pasted elsewhere, so it names the public address, however the admin
    // got here.
    let app_url = laravel::config().app.url.clone();

    Ok(inertia::render("ApiKeys/Index", props! { keys, app_url }))
}

pub async fn create(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(ApiKeyPolicy::create, ()).await?;
    let environments = Environment::query().order_by(Environment::id.asc()).get().await?;

    Ok(inertia::render("ApiKeys/Create", props! { environments }))
}

pub async fn store(Valid(input): Valid<NewApiKey>) -> laravel::Result<Redirect> {
    let environment = Environment::find_or_fail(input.environment_id).await?;
    let (key, secret) = ApiKey::issue(&environment, &input.name).await?;

    inertia::flash("issued_key", IssuedKey { name: key.name, secret })?;

    Ok(redirect!(index))
}

pub async fn destroy(user: Authenticated<User>, api_key: ApiKey) -> laravel::Result<Redirect> {
    user.authorize(ApiKeyPolicy::delete, &api_key).await?;
    api_key.delete().await?;

    Ok(redirect!(index))
}
