use crate::tell_ting::tell_ting;
use crate::{Applied, PlannedWrite, TingClient};
use files::FilesError;
use std::path::Path;

/// Writes a planned change to `target` whole, inside `repo` and, when `walls` (the caller's CODETEAM_ZONE_WALLS value)
/// is given, inside the zone walls. `None` sets no walls; the file is still held to the repository root and a symlink
/// is resolved. A symlink at `target` is written through to its target, so the link stays a link. A create plan never
/// replaces anything that appeared since the plan (a file, a folder or any link, dangling included):
/// `FilesError::Exists`, unless the link itself lies outside the root or the walls (`Refused`). A write whose target or
/// link's target is outside the root or the walls, or onto a dangling link, is `FilesError::Refused`, as is a folder at
/// the path; a missing parent folder inside the walls is created, one above the walls is `Refused`. Nothing is written
/// and Ting is not told on a refusal; any failed write is returned as is and Ting is not told. After a good write Ting
/// is told of the change (A4) under the plan entry's path, relative to `repo`; the answer's note joins the parse-check
/// note and any note on telling Ting.
pub fn apply_within(
    repo: &Path,
    walls: Option<&str>,
    target: &Path,
    plan: &PlannedWrite,
    ting: &dyn TingClient,
) -> Result<Applied, FilesError> {
    if plan.create {
        files::create_atomic_within(repo, walls, target, &plan.bytes)?;
    } else {
        files::write_atomic_within(repo, walls, target, &plan.bytes)?;
    }
    let a4 = tell_ting(ting, repo, &[plan.entry.path.as_str()]);
    let ting_told = a4.is_none();
    let note = match (plan.note.clone(), a4) {
        (Some(parse), Some(told)) => Some(format!("{parse}; {told}")),
        (parse, told) => parse.or(told),
    };
    Ok(Applied { note, ting_told })
}
