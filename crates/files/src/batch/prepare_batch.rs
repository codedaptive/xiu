use super::{finished_record, BatchItem, BatchOutcome};
use crate::disk::Disk;
use crate::read::classify;
use crate::record::{check_batch_path, to_hex};
use crate::record::{BatchRecord, BatchState, FileChange, RecordFile, RecordOp};
use crate::walls::Fence;
use crate::write::found_at::found_at;
use crate::write::is_link::is_link;
use crate::write::link_unsupported::link_unsupported;
use crate::write::resolve_checked::resolve_checked;
use crate::write::resolve_target::resolve_target;
use crate::hash::link_hash;
use crate::{hash_bytes, FilesError, TargetOp};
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
    if let Some(record) = finished_record(disk, root, fence, &batch_id)? {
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
            return Err(FilesError::refused(path, "named twice in the batch"));
        }
    }
    Ok(())
}

fn check_old(change: &FileChange, old_bytes: Option<&[u8]>, link: Option<&Path>) -> Result<(), FilesError> {
    if cfg!(not(unix)) && link.is_some() {
        return Err(link_unsupported(&change.path));
    }
    let found = match link {
        Some(text) => Some(link_hash(text)),
        None => old_bytes.map(hash_bytes),
    };
    if found != change.old_hash {
        return Err(FilesError::Stale { path: change.path.clone(), expected: change.old_hash.clone(), found });
    }
    if old_bytes.is_none() && link.is_none() && change.op != RecordOp::Write {
        return Err(FilesError::Missing { path: change.path.clone() });
    }
    Ok(())
}

fn record_file(disk: &dyn Disk, root: &Path, fence: Fence<'_>, change: &FileChange) -> Result<RecordFile, FilesError> {
    let write = change.op == RecordOp::Write;
    let location = resolve_target(disk, root, fence.walls, &change.path, write)?;
    if write && found_at(disk, &location).map_err(|source| disk_read(&change.path, source))? == Some(true) {
        return Err(FilesError::refused(&change.path, "is a folder"));
    }
    let (old_bytes, link) = read_old(disk, &location, &change.path, change.op)?;
    check_old(change, old_bytes.as_deref(), link.as_deref())?;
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
        old_content: old_bytes.as_deref().map(to_hex),
        old_hash: change.old_hash.clone(),
        new_hash: if change.op == RecordOp::Move { None } else { change.new_hash.clone() },
        link,
    })
}

fn read_old(
    disk: &dyn Disk,
    location: &Path,
    named: &Path,
    op: RecordOp,
) -> Result<(Option<Vec<u8>>, Option<PathBuf>), FilesError> {
    let is_link = is_link(disk, location);
    if op == RecordOp::Write || !is_link {
        return Ok((classify(named, disk.read(location))?, None));
    }
    let text = disk.read_link(location).map_err(|source| disk_read(named, source))?;
    Ok((None, Some(text)))
}

fn disk_read(path: &Path, source: std::io::Error) -> FilesError {
    FilesError::Disk { path: PathBuf::from(path), action: "read", source }
}
