use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::http::handlers::sdk_payloads;
use crate::models::{Environment, Project, SdkConnection, SdkConnectionPolicy, User};

/// The client key isn't here: the model's `creating` hook generates it.
#[laravel::input(fills = SdkConnection)]
#[validate(authorize(SdkConnectionPolicy::create))]
pub struct NewSdkConnection {
    #[validate(required, max_length(64))]
    pub name: String,
    #[validate(required, exists(Environment::id), label = "environment")]
    pub environment_id: u64,
    /// `None` reads every flag.
    #[validate(exists(Project::id).message("Choose a project from the list."))]
    pub project_id: Option<u64>,
}

/// The environment, the project and the key are fixed once a connection exists, so this input has
/// no field that could write them.
#[laravel::input(fills = SdkConnection)]
#[validate(authorize(SdkConnectionPolicy::update, route("sdk_connection")))]
pub struct EditSdkConnection {
    #[validate(required, max_length(64))]
    pub name: String,
}

pub async fn index() -> laravel::Result<Page> {
    let connections = SdkConnection::query()
        .with(SdkConnection::environment)
        .with(SdkConnection::project)
        .order_by(SdkConnection::id.asc())
        .get()
        .await?;

    Ok(inertia::render("SdkConnections/Index", props! { connections }))
}

pub async fn create(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(SdkConnectionPolicy::create, ()).await?;
    let environments = Environment::query().order_by(Environment::id.asc()).get().await?;
    let projects = Project::query().order_by(Project::name.asc()).get().await?;

    Ok(inertia::render(
        "SdkConnections/Create",
        props! { environments, projects },
    ))
}

pub async fn store(Valid(input): Valid<NewSdkConnection>) -> laravel::Result<Redirect> {
    let connection = create!(SdkConnection { ..input }).await?;

    Ok(redirect!(show, &connection))
}

pub async fn show(mut connection: SdkConnection) -> laravel::Result<Page> {
    connection.load(SdkConnection::environment).await?;
    connection.load(SdkConnection::project).await?;
    // Passing the model would fill the parameter with its id, not its key.
    let endpoint = route!(sdk_payloads::show, connection.client_key.as_str())?;
    // The snippet is pasted into app code, so it names the public address, however the admin got here.
    let app_url = laravel::config().app.url.clone();

    Ok(inertia::render(
        "SdkConnections/Show",
        props! { connection, endpoint, app_url },
    ))
}

pub async fn edit(user: Authenticated<User>, mut connection: SdkConnection) -> laravel::Result<Page> {
    user.authorize(SdkConnectionPolicy::update, &connection).await?;
    connection.load(SdkConnection::environment).await?;
    connection.load(SdkConnection::project).await?;

    Ok(inertia::render("SdkConnections/Edit", props! { connection }))
}

pub async fn update(
    mut connection: SdkConnection,
    Valid(input): Valid<EditSdkConnection>,
) -> laravel::Result<Redirect> {
    update!(connection { ..input }).await?;

    Ok(redirect!(show, &connection))
}

pub async fn destroy(user: Authenticated<User>, connection: SdkConnection) -> laravel::Result<Redirect> {
    user.authorize(SdkConnectionPolicy::delete, &connection).await?;
    connection.delete().await?;

    Ok(redirect!(index))
}
