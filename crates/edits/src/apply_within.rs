use crate::tell_ting::tell_ting;
use crate::{Applied, PlannedWrite, TingClient};
use files::FilesError;
use std::path::Path;

/// Writes a planned change to `target` whole, inside `repo` and, when `walls` (the caller's CODETEAM_ZONE_WALLS value)
/// is given, inside the zone walls. `None` sets no walls; the file is still held to the repository root and a symlink
/// is resolved. A symlink at `target` is written through to its target, so the link stays a link. A create plan never
/// replaces a file that appeared since the plan, and a live link at `target` counts as one (`FilesError::Exists`). A
/// target or a link's target outside the root or the walls, or a dangling link, is `FilesError::Refused`, with nothing
/// written and Ting not told; any failed write is returned as is and Ting is not told. After a good write Ting is told
/// of the change (A4) under the plan entry's path, relative to `repo`; the answer's note joins the parse-check note and
/// any note on telling Ting.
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
