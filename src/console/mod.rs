mod inspire;

use laravel::schedule::{self, Schedule};

use crate::actions::reader_usage;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    schedule.call(reader_usage::prune).daily();
}
