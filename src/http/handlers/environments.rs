use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::{Environment, EnvironmentPolicy, User};

#[laravel::input(fills = Environment)]
#[validate(authorize(EnvironmentPolicy::create))]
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
    // A browser leaves an unticked switch out of the form.
    #[serde(default)]
    pub protected: bool,
}

/// The key is fixed once an environment exists, so this input has no field that could write it.
#[laravel::input(fills = Environment)]
#[validate(authorize(EnvironmentPolicy::update, route("environment")))]
pub struct EditEnvironment {
    #[validate(max_length(1000))]
    pub description: Option<String>,
    #[serde(default)]
    pub protected: bool,
}

pub async fn index() -> laravel::Result<Page> {
    let environments = Environment::query().order_by(Environment::id.asc()).get().await?;

    Ok(inertia::render("Environments/Index", props! { environments }))
}

pub async fn create(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(EnvironmentPolicy::create, ()).await?;

    Ok(inertia::render("Environments/Create", ()))
}

pub async fn store(Valid(input): Valid<NewEnvironment>) -> laravel::Result<Redirect> {
    create!(Environment { ..input }).await?;

    Ok(redirect!(index))
}

pub async fn edit(user: Authenticated<User>, environment: Environment) -> laravel::Result<Page> {
    user.authorize(EnvironmentPolicy::update, &environment).await?;

    Ok(inertia::render("Environments/Edit", props! { environment }))
}

pub async fn update(mut environment: Environment, Valid(input): Valid<EditEnvironment>) -> laravel::Result<Redirect> {
    update!(environment { ..input }).await?;

    Ok(redirect!(index))
}

pub async fn destroy(user: Authenticated<User>, environment: Environment) -> laravel::Result<Redirect> {
    user.authorize(EnvironmentPolicy::delete, &environment).await?;
    environment.delete().await?;

    Ok(redirect!(index))
}
