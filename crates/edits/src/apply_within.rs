use crate::{apply_within_on, Applied, PlannedWrite, TingClient};
use files::FilesError;
use std::path::Path;

pub fn apply_within(
    repo: &Path,
    walls: Option<&str>,
    target: &Path,
    plan: &PlannedWrite,
    ting: &dyn TingClient,
) -> Result<Applied, FilesError> {
    apply_within_on(&files::RealDisk, repo, walls, target, plan, ting)
}
