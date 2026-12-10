use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{Project, ProjectPolicy, User};

#[laravel::input(fills = Project)]
#[validate(authorize(ProjectPolicy::create))]
pub struct NewProject {
    // The environment key's rules, with `create` kept free for the form's URL and `none`
    // for the flags list's `?project=none`.
    #[validate(
        bail,
        required,
        max_length(64),
        regex(r"\A[a-z][a-z0-9_.-]*\z").message(
            "The key may only use lowercase letters, digits, dashes, underscores and dots, and must start with a letter."
        ),
        not_one_of("create", "none").message("The keys create and none are reserved."),
        unique(Project::key),
    )]
    pub key: String,
    #[validate(required, max_length(100))]
    pub name: String,
    #[validate(max_length(1000))]
    pub description: Option<String>,
}

/// The key is fixed once a project exists, so this input has no field that could write it.
#[laravel::input(fills = Project)]
#[validate(authorize(ProjectPolicy::update, route("project")))]
pub struct EditProject {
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

pub async fn edit(user: Authenticated<User>, mut project: Project) -> laravel::Result<Page> {
    user.authorize(ProjectPolicy::update, &project).await?;
    project
        .load_count((Project::flags, Project::sdk_connections, Project::api_keys))
        .await?;

    Ok(inertia::render("Projects/Edit", props! { project }))
}

pub async fn update(mut project: Project, Valid(input): Valid<EditProject>) -> laravel::Result<Redirect> {
    update!(project { ..input }).await?;

    Ok(redirect!(index))
}

pub async fn destroy(user: Authenticated<User>, project: Project) -> laravel::Result<Redirect> {
    user.authorize(ProjectPolicy::delete, &project).await?;

    // The foreign keys refuse the delete anyway; this says why, and what to do.
    let uses: Vec<String> = [
        (project.flags().count().await?, "flag", "flags"),
        (
            project.sdk_connections().count().await?,
            "SDK connection",
            "SDK connections",
        ),
        (project.api_keys().count().await?, "API key", "API keys"),
    ]
    .into_iter()
    .filter(|(count, ..)| *count > 0)
    .map(|(count, one, many)| {
        if count == 1 {
            format!("1 {one}")
        } else {
            format!("{count} {many}")
        }
    })
    .collect();
    if !uses.is_empty() {
        invalid!(project => format!("Move or delete its {} first.", sentence(&uses)));
    }
    project.delete().await?;

    Ok(redirect!(index))
}

/// "a", "a and b", or "a, b and c".
fn sentence(parts: &[String]) -> String {
    match parts.split_last() {
        Some((last, [])) => last.clone(),
        Some((last, rest)) => format!("{} and {last}", rest.join(", ")),
        None => String::new(),
    }
}
