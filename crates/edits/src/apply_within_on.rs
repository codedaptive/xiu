use crate::join_notes::join_notes;
use crate::tell_ting::tell_ting;
use crate::{Applied, PlannedWrite, TingClient};
use files::FilesError;
use std::path::Path;

pub fn apply_within_on<T: TingClient + ?Sized>(
    disk: &dyn files::Disk,
    repo: &Path,
    walls: Option<&str>,
    target: &Path,
    plan: &PlannedWrite,
    ting: &T,
) -> Result<Applied, FilesError> {
    if plan.create {
        files::create_atomic_within_on(disk, repo, walls, target, &plan.bytes)?;
    } else {
        files::write_atomic_within_on(disk, repo, walls, target, &plan.bytes)?;
    }
    let a4 = tell_ting(ting, repo, &[plan.entry.path.as_str()]);
    let ting_told = a4.is_none();
    let note = join_notes(plan.note.clone().into_iter().chain(a4));
    Ok(Applied { note, ting_told })
}
