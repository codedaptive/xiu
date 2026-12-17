use std::path::PathBuf;
use std::sync::MutexGuard;

#[path = "scratch_state/drop.rs"]
mod drop;
#[path = "scratch_state/failure_message.rs"]
mod failure_message;
#[path = "scratch_state/finish.rs"]
mod finish;
#[path = "scratch_state/new.rs"]
mod new;
#[path = "scratch_state/raise_failure.rs"]
mod raise_failure;
#[path = "scratch_state/stop.rs"]
mod stop;
#[path = "scratch_state/teardown.rs"]
mod teardown;
#[path = "scratch_state/teardown_report.rs"]
mod teardown_report;

use failure_message::failure_message;
use raise_failure::raise_failure;
pub use teardown_report::TeardownReport;

const MARKERS: [&str; 2] = ["server.pid", "builder.pid"];

pub struct ScratchState {
    path: PathBuf,
    torn_down: bool,
    _lock: MutexGuard<'static, ()>,
}
