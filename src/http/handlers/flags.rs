use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{Field, Rule, RuleError, Rules, ValidatesRequest, ValidationRule, invalid};
use serde::Serialize;

use crate::models::{
    Environment, Flag, FlagEnvironment, FlagPolicy, FlagRevision, Project, TargetingRule, User, ValueType,
};

pub mod environments;
pub mod evaluations;

#[laravel::input(fills = Flag)]
#[validate(authorize(FlagPolicy::create))]
pub struct NewFlag {
    #[validate(
        bail,
        required,
        max_length(64),
        regex(r"\A[a-z][a-z0-9_.-]*\z").message(
            "The key may only use lowercase letters, digits, dashes, underscores and dots, and must start with a letter."
        ),
        not_one_of("create").message("The key create is reserved."),
        unique(Flag::key),
    )]
    pub key: String,
    #[validate(required)]
    pub value_type: ValueType,
    #[validate(max_length(1000))]
    pub description: Option<String>,
    #[fill(skip)]
    #[validate(FitsValueType(None))]
    pub default_value: Option<String>,
    #[validate(exists(Project::id).message("Choose a project from the list."))]
    pub project_id: Option<u64>,
}

/// Key and type are fixed once a flag exists, so this input has no field that could write them.
/// The project isn't: a flag can move to another one or leave it.
#[laravel::input(fills = Flag)]
pub struct EditFlag {
    #[validate(max_length(1000))]
    pub description: Option<String>,
    #[fill(skip)]
    pub default_value: Option<String>,
    #[validate(exists(Project::id).message("Choose a project from the list."))]
    pub project_id: Option<u64>,
}

impl ValidatesRequest for EditFlag {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        let flag: Flag = request.model("flag").await?;

        request.can(FlagPolicy::update, &flag).await
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let flag: Flag = request.model("flag").await?;

        Ok(rules.field("default_value", [Rule::custom(FitsValueType(Some(flag.value_type)))]))
    }
}

/// Checks a default value against a flag type: the one given, or else the request's `value_type`.
pub struct FitsValueType(pub Option<ValueType>);

impl ValidationRule for FitsValueType {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let requested = || {
            let name = field.get("value_type")?.as_str()?.to_owned();
            serde_json::from_value::<ValueType>(name.into()).ok()
        };

        // An unknown type is the `value_type` field's own error.
        let Some(value_type) = self.0.or_else(requested) else {
            return Ok(());
        };

        let text = field.value.and_then(|value| value.as_str()).unwrap_or_default();

        match value_type.parse(text) {
            Some(_) => Ok(()),
            None => Err(field.reject(format!("The :attribute must be {}.", value_type.expected()))),
        }
    }
}

/// `?project=checkout` lists one project's flags and `?project=none` the flags in none.
#[laravel::query]
#[derive(Serialize)]
pub struct FlagFilter {
    #[validate(max_length(64))]
    pub project: Option<String>,
}

pub async fn index(Query(filter): Query<FlagFilter>) -> laravel::Result<Page> {
    let mut flags = Flag::query().with(Flag::published_revision.with(FlagRevision::flag_environments));
    flags = match filter.project.as_deref() {
        None => flags,
        Some("none") => flags.filter(Flag::project_id.is_null()),
        // An unknown key matches no flag, and the page says so.
        Some(key) => flags.has_where(Flag::project, Project::key.eq(key)),
    };
    let flags = flags
        .order_by(Flag::updated_at.desc())
        .order_by(Flag::id.desc())
        .paginate(50)
        .await?
        .appends(&filter);
    let environments = Environment::query().order_by(Environment::id.asc()).get().await?;
    let projects = projects().await?;

    Ok(inertia::render(
        "Flags/Index",
        props! { flags, environments, projects, filter },
    ))
}

async fn projects() -> laravel::Result<Vec<Project>> {
    Project::query().order_by(Project::name.asc()).get().await
}

pub async fn create(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(FlagPolicy::create, ()).await?;
    let projects = projects().await?;

    Ok(inertia::render("Flags/Create", props! { projects }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewFlag>,
) -> laravel::Result<Redirect> {
    let text = input.default_value.as_deref().unwrap_or_default();

    let Some(default_value) = input.value_type.parse(text) else {
        invalid!(default_value => format!("The default value must be {}.", input.value_type.expected()));
    };

    // Creating the flag publishes its revision 1, which names who made it for the history.
    let flag = db::transaction(async |_| {
        let flag = create!(Flag {
            default_value,
            ..&input
        })
        .await?;
        let mut first = flag.revisions().first_or_fail().await?;
        update!(first {
            creator: &user,
            publisher: &user,
        })
        .await?;

        Ok(flag)
    })
    .await?;

    Ok(redirect!(show, &flag))
}

pub async fn show(user: Authenticated<User>, mut flag: Flag) -> laravel::Result<Page> {
    flag.load(Flag::project).await?;
    let live = FlagRevision::query()
        .with(
            FlagRevision::flag_environments
                .query(|rows| rows.order_by(FlagEnvironment::id.asc()))
                .with(FlagEnvironment::targeting_rules.query(|rules| {
                    rules
                        .order_by(TargetingRule::position.asc())
                        .order_by(TargetingRule::id.asc())
                })),
        )
        .find_or_fail(flag.live_revision_id()?)
        .await?;
    let environments = Environment::query().order_by(Environment::id.asc()).get().await?;

    // The policy decides, so the page never has to know what protection means.
    let mut changeable_environments = Vec::new();
    for environment in &environments {
        if user.can(FlagPolicy::update_environment, (&flag, environment)).await? {
            changeable_environments.push(environment.key.clone());
        }
    }

    Ok(inertia::render(
        "Flags/Show",
        props! { flag, live, environments, changeable_environments },
    ))
}

pub async fn edit(user: Authenticated<User>, flag: Flag) -> laravel::Result<Page> {
    user.authorize(FlagPolicy::update, &flag).await?;
    let projects = projects().await?;

    Ok(inertia::render("Flags/Edit", props! { flag, projects }))
}

pub async fn update(mut flag: Flag, Valid(input): Valid<EditFlag>) -> laravel::Result<Redirect> {
    let text = input.default_value.as_deref().unwrap_or_default();

    let Some(default_value) = flag.value_type.parse(text) else {
        invalid!(default_value => format!("The default value must be {}.", flag.value_type.expected()));
    };

    // Until drafts take changes, the live revision changes with the flag's own copy.
    db::transaction(async |_| {
        update!(FlagRevision::query().filter(FlagRevision::id.eq(flag.live_revision_id()?)) {
            default_value: default_value.clone(),
        })
        .await?;
        update!(flag {
            default_value,
            ..&input
        })
        .await?;

        Ok(())
    })
    .await?;

    Ok(redirect!(show, &flag))
}

pub async fn destroy(user: Authenticated<User>, flag: Flag) -> laravel::Result<Redirect> {
    user.authorize(FlagPolicy::delete, &flag).await?;
    flag.delete().await?;

    Ok(redirect!(index))
}
