//! prepare_batch: refuse a path check_batch_path refuses, or one outside the root or walls, under a file, or needing
//! a folder above the walls, then recognise a repeat, or check every item against the disk and build the batch's
//! pending record.

use super::{finished_record, BatchItem, BatchOutcome};
use crate::read::classify;
use crate::record::{check_batch_path, to_hex};
use crate::record::{BatchRecord, BatchState, FileChange, RecordFile, RecordOp};
use crate::walls::Fence;
use crate::write::link_unsupported::link_unsupported;
use crate::write::check_parents::check_parents;
use crate::write::found_at::found_at;
use crate::write::resolve_target::resolve_target;
use crate::hash::link_hash;
use crate::{hash_bytes, FilesError, TargetOp};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

pub(crate) fn prepare_batch(
    root: &Path,
    fence: Fence<'_>,
    canonical: &[u8],
    items: &[BatchItem],
) -> Result<(BatchRecord, BatchOutcome), FilesError> {
    let changes: Vec<FileChange> = items.iter().map(item_change).collect();
    for change in &changes {
        std::iter::once(&change.path).chain(&change.destination).try_for_each(|path| check_batch_path(path))?;
    }
    changes.iter().try_for_each(|change| resolve_change(root, fence.walls, change))?;
    let batch_id = hash_bytes(canonical);
    if let Some(record) = finished_record(root, fence, &batch_id)? {
        return Ok((record, BatchOutcome { batch_id, files: changes, already_done: true }));
    }
    refuse_named_twice(&changes)?;
    let files = changes.iter().map(|change| record_file(root, fence, change)).collect::<Result<_, _>>()?;
    let record = BatchRecord { batch_id: batch_id.clone(), state: BatchState::Pending, files };
    Ok((record, BatchOutcome { batch_id, files: changes, already_done: false }))
}

/// A Move's file keeps its hash, so its old and new hash are both the one the caller expects.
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

/// A written path is followed through a symlink to the file it would reach; a Move's source and a Delete's path are
/// removed themselves, so only their own location is checked. A Move destination is checked at its own location,
/// never followed: nothing is written through it, since record_file answers Exists for any path already there (a
/// symlink included) and a moved link is made at that location. Each resolved location's parents are then checked
/// as apply's forms check them: a parent that is a file is Refused, and for a Write or a Move destination a folder
/// it would make above the walls is Refused. Only the parents are checked here, so what is at each path is still
/// answered by record_file.
fn resolve_change(root: &Path, walls: Option<&str>, change: &FileChange) -> Result<(), FilesError> {
    let (follow, op) = if change.op == RecordOp::Write { (true, TargetOp::Write) } else { (false, TargetOp::Delete) };
    let target = resolve_target(root, walls, &change.path, follow)?;
    check_parents(root, walls, &change.path, &target, op)?;
    change.destination.iter().try_for_each(|destination| {
        let target = resolve_target(root, walls, destination, false)?;
        check_parents(root, walls, destination, &target, TargetOp::Create).map(drop)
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

fn record_file(root: &Path, fence: Fence<'_>, change: &FileChange) -> Result<RecordFile, FilesError> {
    let write = change.op == RecordOp::Write;
    let location = resolve_target(root, fence.walls, &change.path, write)?;
    if write && found_at(&location).map_err(|source| disk_read(&change.path, source))? == Some(true) {
        return Err(FilesError::refused(&change.path, "is a folder"));
    }
    let (old_bytes, link) = read_old(&location, &change.path, change.op)?;
    check_old(change, old_bytes.as_deref(), link.as_deref())?;
    if let Some(destination) = &change.destination {
        let that_location = root.join(destination);
        if let Some(folder) = found_at(&that_location).map_err(|source| disk_read(destination, source))? {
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

fn read_old(location: &Path, named: &Path, op: RecordOp) -> Result<(Option<Vec<u8>>, Option<PathBuf>), FilesError> {
    let is_link = std::fs::symlink_metadata(location).is_ok_and(|metadata| metadata.file_type().is_symlink());
    if op == RecordOp::Write || !is_link {
        return Ok((classify(named, std::fs::read(location))?, None));
    }
    let text = std::fs::read_link(location).map_err(|source| disk_read(named, source))?;
    Ok((None, Some(text)))
}

fn disk_read(path: &Path, source: std::io::Error) -> FilesError {
    FilesError::Disk { path: PathBuf::from(path), action: "read", source }
}
