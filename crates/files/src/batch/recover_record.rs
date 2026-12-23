use super::{sweep_temps, Recovered, RecoveryAction};
use crate::disk::Disk;
use crate::error::slash_path;
use crate::record::{restore_record, BatchRecord};
use crate::walls::Fence;
use crate::write::resolve_target::resolve_target;
use crate::write::delete_file_within_on;
use crate::{FilesError, RefusedWhy};
use std::io::ErrorKind;
use std::iter;
use std::path::{Path, PathBuf};

pub(crate) fn recover_record(
    disk: &dyn Disk,
    root: &Path,
    fence: Fence<'_>,
    record_file: &Path,
    record: &BatchRecord,
    dry_run: bool,
) -> Result<Recovered, FilesError> {
    let restored = restore_record(disk, root, fence, record, dry_run).map_err(|error| match error {
        FilesError::Stale { path, .. } => FilesError::refused_as(
            &path,
            format!(
                "matches neither side of batch record {}; nothing in that batch was touched",
                slash_path(record_file.strip_prefix(root).unwrap_or(record_file))
            ),
            RefusedWhy::Other,
        ),
        other => other,
    })?;
    if !dry_run {
        let mut locations = Vec::new();
        for file in &record.files {
            for path in iter::once(&file.path).chain(&file.destination) {
                locations.extend(sweep_locations(disk, root, fence, path, file.link.is_none())?);
            }
        }
        for location in &locations {
            sweep_temps(disk, location)?;
        }
        delete_file_within_on(disk, root, None, record_file)?;
    }
    Ok(Recovered {
        batch_id: record.batch_id.clone(),
        action: RecoveryAction::Undone,
        files: restored.into_iter().map(|change| change.path).collect(),
    })
}

fn sweep_locations(
    disk: &dyn Disk,
    root: &Path,
    Fence { walls }: Fence<'_>,
    path: &Path,
    follow: bool,
) -> Result<Vec<PathBuf>, FilesError> {
    let location = resolve_target(disk, root, walls, path, false)?;
    if !follow || disk.metadata(&location).is_err_and(|error| error.kind() == ErrorKind::NotFound) {
        return Ok(vec![location]);
    }
    let target = resolve_target(disk, root, walls, path, true)?;
    Ok(if target == location { vec![location] } else { vec![location, target] })
}
