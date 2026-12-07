use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::models::{Environment, SdkConnection};

/// The client key isn't here: the model's `creating` hook generates it.
#[laravel::input(fills = SdkConnection)]
#[validate(authenticated)]
pub struct NewSdkConnection {
    #[validate(required, max_length(64))]
    pub name: String,
    #[validate(required, exists(Environment::id), label = "environment")]
    pub environment_id: u64,
}

pub async fn index() -> laravel::Result<Page> {
    let connections = SdkConnection::query()
        .with(SdkConnection::environment)
        .order_by(SdkConnection::id.asc())
        .get()
        .await?;

    Ok(inertia::render("SdkConnections/Index", props! { connections }))
}

pub async fn create() -> laravel::Result<Page> {
    let environments = Environment::query().order_by(Environment::id.asc()).get().await?;

    Ok(inertia::render("SdkConnections/Create", props! { environments }))
}

pub async fn store(Valid(input): Valid<NewSdkConnection>) -> laravel::Result<Redirect> {
    create!(SdkConnection { ..input }).await?;

    Ok(redirect!(index))
}
