use laravel::inertia::{self, Page, props};

use crate::models::Flag;

pub async fn index() -> laravel::Result<Page> {
    let flags = Flag::query()
        .order_by(Flag::updated_at.desc())
        .order_by(Flag::id.desc())
        .paginate(50)
        .await?;

    Ok(inertia::render("Flags/Index", props! { flags }))
}

pub async fn show(flag: Flag) -> Page {
    inertia::render("Flags/Show", props! { flag })
}
