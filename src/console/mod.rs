mod data_setup;
mod eval_tools;
mod inspire;
mod tools_run;

use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
}
