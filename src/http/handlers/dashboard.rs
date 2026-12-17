use laravel::inertia::{self, Page, props};
use laravel::pagination::{self, Paginator};
use laravel::prelude::*;
use serde::Serialize;

use crate::actions::dashboard::{EnvironmentDetails, FlagRow, FlagStates};

const PER_PAGE: u64 = 50;

/// `?environment=staging` shows one environment, and `?differs=1` keeps the flags that read
/// differently somewhere else.
#[laravel::query]
#[derive(Serialize)]
pub struct DashboardFilter {
    #[validate(max_length(64))]
    pub environment: Option<String>,
    #[validate(one_of("1"))]
    pub differs: Option<String>,
}

#[laravel::auth::page(home)]
pub async fn show(Query(filter): Query<DashboardFilter>) -> laravel::Result<Page> {
    let states = FlagStates::load().await?;
    let total_flags = states.total();
    let environments = states.summaries();
    let shown = states.pick(filter.environment.as_deref());
    let environment = shown.map(|index| states.environments[index].clone());
    let details = match &environment {
        Some(environment) => Some(EnvironmentDetails::load(environment).await?),
        None => None,
    };
    let (tiles, readers) = details.map(|details| (details.tiles, details.readers)).unzip();
    let environment = environment.map(|environment| environment.key);
    let flags = shown.map(|index| page(states.rows(index), &filter));

    Ok(inertia::render(
        "Dashboard",
        props! { environments, environment, total_flags, tiles, readers, flags, filter },
    ))
}

/// One page of the rows the filter keeps. Whether a flag differs is only known once its states
/// are worked out, so the paging happens here rather than in the query.
fn page(rows: Vec<FlagRow>, filter: &DashboardFilter) -> Paginator<FlagRow> {
    let rows: Vec<FlagRow> = rows
        .into_iter()
        .filter(|row| filter.differs.is_none() || row.differs())
        .collect();
    let total = rows.len() as u64;
    let page = pagination::current_page();
    let offset = ((page - 1) * PER_PAGE) as usize;
    let items = rows.into_iter().skip(offset).take(PER_PAGE as usize).collect();

    Paginator::new(items, total, PER_PAGE, page).appends(filter)
}
