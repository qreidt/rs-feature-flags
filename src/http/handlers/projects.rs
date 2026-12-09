use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::models::{Project, ProjectPolicy, User};

#[laravel::input(fills = Project)]
#[validate(authorize(ProjectPolicy::create))]
pub struct NewProject {
    // The environment key's rules, with `create` kept free for the form's URL.
    #[validate(
        bail,
        required,
        max_length(64),
        regex(r"\A[a-z][a-z0-9_.-]*\z").message(
            "The key may only use lowercase letters, digits, dashes, underscores and dots, and must start with a letter."
        ),
        not_one_of("create").message("The key create is reserved."),
        unique(Project::key),
    )]
    pub key: String,
    #[validate(required, max_length(100))]
    pub name: String,
    #[validate(max_length(1000))]
    pub description: Option<String>,
}

pub async fn index() -> laravel::Result<Page> {
    let projects = Project::query()
        .with_count(Project::flags)
        .order_by(Project::name.asc())
        .get()
        .await?;

    Ok(inertia::render("Projects/Index", props! { projects }))
}

pub async fn create(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(ProjectPolicy::create, ()).await?;

    Ok(inertia::render("Projects/Create", ()))
}

pub async fn store(Valid(input): Valid<NewProject>) -> laravel::Result<Redirect> {
    create!(Project { ..input }).await?;

    Ok(redirect!(index))
}
