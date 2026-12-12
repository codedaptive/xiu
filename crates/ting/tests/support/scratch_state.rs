use std::path::PathBuf;
use std::sync::MutexGuard;

#[path = "scratch_state/drop.rs"]
mod drop;
#[path = "scratch_state/new.rs"]
mod new;

pub struct ScratchState {
    path: PathBuf,
    _lock: MutexGuard<'static, ()>,
}
