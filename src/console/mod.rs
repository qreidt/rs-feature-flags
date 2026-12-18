mod inspire;

use laravel::schedule::{self, Schedule};

use crate::actions::{open_streams, reader_usage};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    schedule.call(reader_usage::prune).daily();
    schedule.call(open_streams::prune).daily();
}
