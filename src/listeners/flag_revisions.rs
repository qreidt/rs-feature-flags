use laravel::event::{Event, listener};
use laravel::model::Created;

use crate::actions::revisions;
use crate::models::Flag;

/// At dispatch, so a flag and its revision 1 commit or roll back together. Seeders mute events,
/// so the `flags` seeder calls `create_first` itself.
#[listener(at_dispatch)]
pub async fn flag_created(event: Event<Created<Flag>>) -> laravel::Result<()> {
    revisions::create_first(&event.model).await?;

    Ok(())
}
