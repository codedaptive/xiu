use super::{sweep_temps, Recovered, RecoveryAction};
use crate::disk::RealDisk;
use crate::error::slash_path;
use crate::record::{restore_record, BatchRecord};
use crate::walls::Fence;
use crate::write::resolve_target::resolve_target;
use crate::{delete_file_within, FilesError};
use std::io::ErrorKind;
use std::iter;
use std::path::{Path, PathBuf};

/// `record_file` is the record's own path; a refusal names it relative to `root`, with "/" separators. A file at
/// neither side refuses the whole record: nothing is touched and the record is kept. With dry_run nothing is written
/// or deleted. Every sweep location is resolved and checked before any temp is swept: one that is refused stops the
/// record before anything is swept, and the record is kept. The record is deleted held to the root, not the walls,
/// and a link there is removed itself, never its target.
pub(crate) fn recover_record(
    root: &Path,
    fence: Fence<'_>,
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
        let mut locations = Vec::new();
        for file in &record.files {
            for path in iter::once(&file.path).chain(&file.destination) {
                locations.extend(sweep_locations(root, fence, path, file.link.is_none())?);
            }
        }
        for location in &locations {
            sweep_temps(location)?;
        }
        delete_file_within(root, None, record_file)?;
    }
    Ok(Recovered {
        batch_id: record.batch_id.clone(),
        action: RecoveryAction::Undone,
        files: restored.into_iter().map(|change| change.path).collect(),
    })
}

fn sweep_locations(
    root: &Path,
    Fence { walls }: Fence<'_>,
    path: &Path,
    follow: bool,
) -> Result<Vec<PathBuf>, FilesError> {
    let location = resolve_target(&RealDisk, root, walls, path, false)?;
    if !follow || std::fs::metadata(&location).is_err_and(|error| error.kind() == ErrorKind::NotFound) {
        return Ok(vec![location]);
    }
    let target = resolve_target(&RealDisk, root, walls, path, true)?;
    Ok(if target == location { vec![location] } else { vec![location, target] })
}
