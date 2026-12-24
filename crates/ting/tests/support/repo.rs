use std::path::PathBuf;

#[path = "repo/drop.rs"]
mod drop;
#[path = "repo/new.rs"]
mod new;
#[path = "repo/with.rs"]
mod with;

use super::{init_repo, remove_scratch, scratch_root, ScratchState};

pub struct Repo(pub PathBuf, ScratchState, PathBuf);
