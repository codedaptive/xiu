use super::{done_record_checked, BatchItem, BatchOutcome};
use crate::disk::Disk;
use crate::read::{read_current_side, CurrentSide};
use crate::record::{check_batch_path, to_hex};
use crate::record::{BatchRecord, BatchState, FileChange, RecordFile, RecordOp};
use crate::walls::Fence;
use crate::write::found_at::found_at;
use crate::write::link_unsupported::link_unsupported;
use crate::write::resolve_checked::resolve_checked;
use crate::write::resolve_target::resolve_target;
use crate::{hash_bytes, FilesError, RefusedWhy, TargetOp};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

pub(crate) fn prepare_batch(
    disk: &dyn Disk,
    root: &Path,
    fence: Fence<'_>,
    canonical: &[u8],
    items: &[BatchItem],
) -> Result<(BatchRecord, BatchOutcome), FilesError> {
    let changes: Vec<FileChange> = items.iter().map(item_change).collect();
    for change in &changes {
        std::iter::once(&change.path).chain(&change.destination).try_for_each(|path| check_batch_path(path))?;
    }
    changes.iter().try_for_each(|change| resolve_change(disk, root, fence.walls, change))?;
    let batch_id = hash_bytes(canonical);
    if let Some(record) = done_record_checked(disk, root, fence, &batch_id, |_| Ok(()))? {
        return Ok((record, BatchOutcome { batch_id, files: changes, already_done: true }));
    }
    refuse_named_twice(&changes)?;
    let files = changes.iter().map(|change| record_file(disk, root, fence, change)).collect::<Result<_, _>>()?;
    let record = BatchRecord { batch_id: batch_id.clone(), state: BatchState::Pending, files };
    Ok((record, BatchOutcome { batch_id, files: changes, already_done: false }))
}

fn item_change(item: &BatchItem) -> FileChange {
    let (op, path, destination, old_hash, new_hash) = match item {
        BatchItem::Write { path, old_hash, bytes } => (RecordOp::Write, path, None, old_hash, Some(hash_bytes(bytes))),
        BatchItem::Move { path, destination, old_hash } => {
            (RecordOp::Move, path, Some(destination.clone()), old_hash, old_hash.clone())
        }
        BatchItem::Delete { path, old_hash } => (RecordOp::Delete, path, None, old_hash, None),
    };
    FileChange { op, path: path.clone(), destination, old_hash: old_hash.clone(), new_hash }
}

fn resolve_change(disk: &dyn Disk, root: &Path, walls: Option<&str>, change: &FileChange) -> Result<(), FilesError> {
    let op = if change.op == RecordOp::Write { TargetOp::Write } else { TargetOp::Delete };
    resolve_checked(disk, root, walls, &change.path, op)?;
    change.destination.iter().try_for_each(|destination| {
        resolve_checked(disk, root, walls, destination, TargetOp::Create).map(drop)
    })
}

fn refuse_named_twice(changes: &[FileChange]) -> Result<(), FilesError> {
    let mut seen = HashSet::new();
    let paths = changes.iter().flat_map(|change| std::iter::once(&change.path).chain(&change.destination));
    for path in paths {
        if !seen.insert(path) {
            return Err(FilesError::refused_as(path, "named twice in the batch", RefusedWhy::Other));
        }
    }
    Ok(())
}

fn check_old(change: &FileChange, side: &CurrentSide) -> Result<(), FilesError> {
    if cfg!(not(unix)) && side.link.is_some() {
        return Err(link_unsupported(&change.path));
    }
    if side.hash != change.old_hash {
        return Err(FilesError::Stale {
            path: change.path.clone(), expected: change.old_hash.clone(), found: side.hash.clone(),
        });
    }
    if side.bytes.is_none() && side.link.is_none() && change.op != RecordOp::Write {
        return Err(FilesError::Missing { path: change.path.clone() });
    }
    Ok(())
}

fn record_file(disk: &dyn Disk, root: &Path, fence: Fence<'_>, change: &FileChange) -> Result<RecordFile, FilesError> {
    let write = change.op == RecordOp::Write;
    let location = resolve_target(disk, root, fence.walls, &change.path, write)?;
    if write {
        FilesError::refuse_folder(
            &change.path,
            found_at(disk, &location).map_err(|source| disk_read(&change.path, source))?,
        )?;
    }
    let side = read_current_side(disk, &location, &change.path)?;
    check_old(change, &side)?;
    if let Some(destination) = &change.destination {
        let that_location = root.join(destination);
        if let Some(folder) = found_at(disk, &that_location).map_err(|source| disk_read(destination, source))? {
            return Err(FilesError::Exists { path: destination.clone(), folder });
        }
    }
    Ok(RecordFile {
        op: change.op,
        path: change.path.clone(),
        destination: change.destination.clone(),
        old_content: side.bytes.as_deref().map(to_hex),
        old_hash: change.old_hash.clone(),
        new_hash: if change.op == RecordOp::Move { None } else { change.new_hash.clone() },
        link: side.link,
    })
}

fn disk_read(path: &Path, source: std::io::Error) -> FilesError {
    FilesError::Disk { path: PathBuf::from(path), action: "read", source }
}
