use std::ffi::OsString;
use std::path::PathBuf;
use std::sync::MutexGuard;

#[path = "scratch_state/drop.rs"]
mod drop;
#[path = "scratch_state/failure_message.rs"]
mod failure_message;
#[path = "scratch_state/finish.rs"]
mod finish;
#[path = "scratch_state/isolate_home.rs"]
mod isolate_home;
#[path = "scratch_state/new.rs"]
mod new;
#[path = "scratch_state/raise_failure.rs"]
mod raise_failure;
#[path = "scratch_state/retry_teardown.rs"]
mod retry_teardown;
#[path = "scratch_state/teardown.rs"]
mod teardown;

use super::bounded;
use failure_message::failure_message;
use isolate_home::isolate_home;
use raise_failure::raise_failure;
pub use retry_teardown::retry_teardown;
pub use ting::TeardownReport;

pub struct ScratchState {
    path: PathBuf,
    saved_env: Vec<(&'static str, Option<OsString>)>,
    torn_down: bool,
    _lock: MutexGuard<'static, ()>,
}
