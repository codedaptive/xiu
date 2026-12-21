use std::path::PathBuf;
use std::sync::MutexGuard;

#[path = "bounded.rs"]
mod bounded;
#[path = "call_bound.rs"]
mod call_bound;
#[path = "scratch_state/drop.rs"]
mod drop;
#[path = "scratch_state/failure_message.rs"]
mod failure_message;
#[path = "scratch_state/new.rs"]
mod new;
#[path = "scratch_state/raise_failure.rs"]
mod raise_failure;
#[path = "scratch_state/teardown.rs"]
mod teardown;

pub use bounded::bounded;
pub use call_bound::CALL_BOUND;
use failure_message::failure_message;
use raise_failure::raise_failure;
pub use ting::TeardownReport;

pub struct ScratchState {
    path: PathBuf,
    torn_down: bool,
    _lock: MutexGuard<'static, ()>,
}
