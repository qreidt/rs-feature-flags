use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::models::Environment;

#[laravel::input(fills = Environment)]
#[validate(authenticated)]
pub struct NewEnvironment {
    #[validate(
        bail,
        required,
        max_length(64),
        regex(r"\A[a-z][a-z0-9_.-]*\z").message(
            "The key may only use lowercase letters, digits, dashes, underscores and dots, and must start with a letter."
        ),
        not_one_of("create").message("The key create is reserved."),
        unique(Environment::key),
    )]
    pub key: String,
    #[validate(max_length(1000))]
    pub description: Option<String>,
}

pub async fn index() -> laravel::Result<Page> {
    let environments = Environment::query().order_by(Environment::id.asc()).get().await?;

    Ok(inertia::render("Environments/Index", props! { environments }))
}

pub async fn create() -> Page {
    inertia::render("Environments/Create", ())
}

pub async fn store(Valid(input): Valid<NewEnvironment>) -> laravel::Result<Redirect> {
    create!(Environment { ..input }).await?;

    Ok(redirect!(index))
}
