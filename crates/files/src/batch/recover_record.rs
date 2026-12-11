//! recover_record: undo one pending batch record, clear the temps a kill left beside its files, then delete it.

use super::{sweep_temps, Recovered, RecoveryAction};
use crate::error::slash_path;
use crate::record::{restore_record, BatchRecord};
use crate::walls::Fence;
use crate::write::resolve_target::resolve_target;
use crate::{delete_file, delete_file_within, FilesError};
use std::iter;
use std::path::Path;

/// `record_file` is the record's own path; a refusal names it relative to `root`, with "/" separators. A file at
/// neither side refuses the whole record: nothing is touched and the record is kept. With dry_run nothing is written
/// or deleted. With a fence the record is deleted held to the root, not the walls, and a link there is removed itself,
/// never its target; without one (the deprecated unfenced forms) it is deleted as given.
pub(crate) fn recover_record(
    root: &Path,
    fence: Option<Fence<'_>>,
    record_file: &Path,
    record: &BatchRecord,
    dry_run: bool,
) -> Result<Recovered, FilesError> {
    let restored = restore_record(root, fence, record, dry_run).map_err(|error| match error {
        FilesError::Stale { path, .. } => FilesError::Refused {
            path,
            reason: format!(
                "matches neither side of batch record {}; nothing in that batch was touched",
                slash_path(record_file.strip_prefix(root).unwrap_or(record_file))
            ),
        },
        other => other,
    })?;
    if !dry_run {
        for file in &record.files {
            for path in iter::once(&file.path).chain(&file.destination) {
                sweep_beside(root, fence, path)?;
            }
        }
        match fence {
            Some(_) => delete_file_within(root, None, record_file)?,
            None => delete_file(record_file)?,
        }
    }
    Ok(Recovered {
        batch_id: record.batch_id.clone(),
        action: RecoveryAction::Undone,
        files: restored.into_iter().map(|change| change.path).collect(),
    })
}

/// Sweeps beside `root.join(path)`; with a fence, also beside the file a symlink there resolves to, since a write
/// through a link puts its temp beside the target. A path that no longer resolves is left: restore_record already
/// held every side to the fence, so its refusal would have been raised before this point.
fn sweep_beside(root: &Path, fence: Option<Fence<'_>>, path: &Path) -> Result<(), FilesError> {
    let location = root.join(path);
    sweep_temps(&location)?;
    let Some(Fence { walls }) = fence else {
        return Ok(());
    };
    match resolve_target(root, walls, path, true) {
        Ok(target) if target != location => sweep_temps(&target),
        _ => Ok(()),
    }
}
