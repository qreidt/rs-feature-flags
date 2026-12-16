use laravel::db::{self, Builder};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{Field, Rule, RuleError, Rules, ValidatesRequest, ValidationRule, invalid};
use serde::Serialize;
use serde_json::json;

use crate::actions;
use crate::actions::revisions::{Heads, Snapshot};
use crate::models::{
    Attribute, Environment, Flag, FlagEnvironment, FlagPolicy, FlagRevision, GroupSummary, Project, RevisionStatus,
    User, ValueType,
};

pub mod default_value;
pub mod draft;
pub mod environments;
pub mod evaluations;
pub mod revisions;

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

/// `?project=checkout` lists one project's flags and `?project=none` the flags in none. `?search=`
/// matches any part of the key, and `?status=draft` keeps the flags with an open draft.
#[laravel::query]
#[derive(Serialize)]
pub struct FlagFilter {
    #[validate(max_length(64))]
    pub project: Option<String>,
    #[validate(max_length(64))]
    pub search: Option<String>,
    #[validate(one_of("draft"))]
    pub status: Option<String>,
}

impl FlagFilter {
    /// The flags the search and the project leave, which both tabs count.
    fn matching(&self) -> Builder<Flag> {
        let flags = Flag::query().when_some(self.search.as_deref(), |flags, search| {
            flags.filter(Flag::key.contains(search))
        });

        match self.project.as_deref() {
            None => flags,
            Some("none") => flags.filter(Flag::project_id.is_null()),
            // An unknown key matches no flag, and the page says so.
            Some(key) => flags.has_where(Flag::project, Project::key.eq(key)),
        }
    }

    fn drafts(&self) -> Builder<Flag> {
        self.matching()
            .has_where(Flag::revisions, FlagRevision::status.eq(RevisionStatus::Draft))
    }
}

/// How many flags each tab lists under the current search and project.
#[derive(Serialize)]
pub struct FlagCounts {
    all: u64,
    drafts: u64,
}

pub async fn index(Query(filter): Query<FlagFilter>) -> laravel::Result<Page> {
    let flags = if filter.status.is_some() {
        filter.drafts()
    } else {
        filter.matching()
    };
    let flags = flags
        .with(
            Flag::published_revision
                .with(FlagRevision::flag_environments.query(|rows| rows.with_count(FlagEnvironment::targeting_rules))),
        )
        .order_by(Flag::updated_at.desc())
        .order_by(Flag::id.desc())
        .paginate(50)
        .await?
        .appends(&filter);
    let counts = FlagCounts {
        all: filter.matching().count().await?,
        drafts: filter.drafts().count().await?,
    };
    let projects = projects().await?;

    Ok(inertia::render(
        "Flags/Index",
        props! { flags, counts, projects, filter },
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
        let details = json!({ "value_type": flag.value_type, "default_value": flag.default_value });
        actions::audit::record(&user, "flag.created", &flag, details).await?;

        Ok(flag)
    })
    .await?;

    Ok(redirect!(show, &flag))
}

/// `?view=live` shows the live revision while a draft is open. Without it, a tab shows the draft.
#[laravel::query]
pub struct RevisionView {
    #[validate(one_of("live"))]
    pub view: Option<String>,
}

/// What every tab of a flag's page says above its own content.
#[derive(Serialize)]
pub struct Header {
    project: Option<Project>,
    /// The live revision's number.
    live: i32,
    draft: Option<OpenDraft>,
    /// Whether the tab shows the live revision though a draft is open.
    viewing_live: bool,
}

#[derive(Serialize)]
struct OpenDraft {
    number: i32,
    changes: usize,
}

impl Header {
    pub fn viewing(mut self, view: &RevisionView) -> Self {
        self.viewing_live = self.draft.is_some() && view.view.is_some();
        self
    }
}

pub async fn header(flag: &Flag, heads: &Heads) -> laravel::Result<Header> {
    let live = Snapshot::from(&heads.live);

    Ok(Header {
        project: flag.project().first().await?,
        live: heads.live.number,
        draft: heads.draft.as_ref().map(|draft| OpenDraft {
            number: draft.number,
            changes: actions::revisions::diff(&live, &Snapshot::from(draft)).len(),
        }),
        viewing_live: false,
    })
}

/// The Overview tab. It gets both revisions, so the draft can be told from what apps have.
pub async fn show(flag: Flag, Query(view): Query<RevisionView>) -> laravel::Result<Page> {
    let heads = actions::revisions::heads(&flag).await?;
    let header = header(&flag, &heads).await?.viewing(&view);
    let Heads { live, draft } = heads;
    let environments = Environment::query().order_by(Environment::id.asc()).get().await?;
    let saved_groups = GroupSummary::named_in(
        [Some(&live), draft.as_ref()]
            .into_iter()
            .flatten()
            .flat_map(|revision| revision.flag_environments.iter())
            .flat_map(|row| row.targeting_rules.iter())
            .flat_map(|rule| rule.conditions.iter()),
    )
    .await?;
    let attributes = Attribute::schema().await?;

    Ok(inertia::render(
        "Flags/Show",
        props! { flag, header, live, draft, environments, saved_groups, attributes },
    ))
}

/// The form shows the default value the flag page does: the draft's when a draft is open.
pub async fn edit(user: Authenticated<User>, flag: Flag) -> laravel::Result<Page> {
    user.authorize(FlagPolicy::update, &flag).await?;
    let projects = projects().await?;
    let default_value = actions::revisions::current(&flag).await?.default_value;

    Ok(inertia::render("Flags/Edit", props! { flag, default_value, projects }))
}

/// Description and project are labels, so they save at once. The default value is behavior: a new
/// one goes to the flag's draft, and an unchanged one opens nothing.
pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut flag: Flag,
    Valid(input): Valid<EditFlag>,
) -> laravel::Result<Redirect> {
    let text = input.default_value.as_deref().unwrap_or_default();

    let Some(default_value) = flag.value_type.parse(text) else {
        invalid!(default_value => format!("The default value must be {}.", flag.value_type.expected()));
    };

    // Labels only: a new default value records the draft it opens, not a flag update.
    let labels = actions::audit::changes()
        .field("description", &flag.description, &input.description)
        .field("project_id", &flag.project_id, &input.project_id);

    db::transaction(async |_| {
        update!(flag { ..&input }).await?;
        if !labels.is_empty() {
            actions::audit::record(&user, "flag.updated", &flag, labels.into_value()).await?;
        }

        if actions::revisions::current(&flag).await?.default_value != default_value {
            let mut draft = actions::revisions::draft(&flag, &user).await?;
            update!(draft { default_value }).await?;
        }

        Ok(())
    })
    .await?;

    Ok(redirect!(show, &flag))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, flag: Flag) -> laravel::Result<Redirect> {
    user.authorize(FlagPolicy::delete, &flag).await?;

    db::transaction(async |_| {
        actions::audit::record(&user, "flag.deleted", &flag, json!({})).await?;
        flag.delete().await
    })
    .await?;

    Ok(redirect!(index))
}
