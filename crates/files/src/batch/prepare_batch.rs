//! prepare_batch: refuse a path check_batch_path refuses, or with a fence one outside the root or walls, then
//! recognise a repeat, or check every item against the disk and build the batch's pending record.

use super::{BatchItem, BatchOutcome};
use crate::record::{check_batch_path, current_hash, read_record, record_path, record_sides, to_hex};
use crate::record::{BatchRecord, BatchState, FileChange, RecordFile, RecordOp};
use crate::walls::Fence;
use crate::write::resolve_target::resolve_target;
use crate::{hash_bytes, read_current, FilesError};
use std::collections::HashSet;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// Reads only: nothing is written, so a Stale, Missing, Exists or Refused leaves the disk as it was. Every path is
/// checked before the disk is read, so a refused path reads nothing. With a fence every path is also resolved
/// against the root and walls before any record or file is read; the first refusal wins.
pub(crate) fn prepare_batch(
    root: &Path,
    fence: Option<Fence<'_>>,
    canonical: &[u8],
    items: &[BatchItem],
) -> Result<(BatchRecord, BatchOutcome), FilesError> {
    let changes: Vec<FileChange> = items.iter().map(item_change).collect();
    for change in &changes {
        std::iter::once(&change.path).chain(&change.destination).try_for_each(|path| check_batch_path(path))?;
    }
    if let Some(Fence { walls }) = fence {
        changes.iter().try_for_each(|change| resolve_change(root, walls, change))?;
    }
    let batch_id = hash_bytes(canonical);
    if let Some(record) = finished_record(root, &batch_id)? {
        return Ok((record, BatchOutcome { batch_id, files: changes, already_done: true }));
    }
    refuse_named_twice(&changes)?;
    let files = changes.iter().map(|change| record_file(root, change)).collect::<Result<_, _>>()?;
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

/// A written path and a Move's destination are followed through a symlink to the file they would reach; a Move's
/// source and a Delete's path are removed themselves, so only their own location is checked.
fn resolve_change(root: &Path, walls: Option<&str>, change: &FileChange) -> Result<(), FilesError> {
    resolve_target(root, walls, &change.path, change.op == RecordOp::Write)?;
    change.destination.iter().try_for_each(|destination| resolve_target(root, walls, destination, true).map(drop))
}

/// The batch's record when it is done and every path it changed still holds what the batch left there.
fn finished_record(root: &Path, batch_id: &str) -> Result<Option<BatchRecord>, FilesError> {
    let Some(record) = read_record(&record_path(root, batch_id)?)? else {
        return Ok(None);
    };
    if record.state != BatchState::Done {
        return Ok(None);
    }
    for side in record_sides(&record)? {
        if current_hash(&root.join(&side.path))? != side.new_hash {
            return Ok(None);
        }
    }
    Ok(Some(record))
}

fn refuse_named_twice(changes: &[FileChange]) -> Result<(), FilesError> {
    let mut seen = HashSet::new();
    let paths = changes.iter().flat_map(|change| std::iter::once(&change.path).chain(&change.destination));
    for path in paths {
        if !seen.insert(path) {
            return Err(FilesError::Refused { path: path.clone(), reason: "named twice in the batch".to_string() });
        }
    }
    Ok(())
}

/// The path's bytes are read once and hashed, so the record keeps exactly the bytes that matched the caller's hash.
fn record_file(root: &Path, change: &FileChange) -> Result<RecordFile, FilesError> {
    let old_bytes = read_current(&root.join(&change.path))?;
    let found = old_bytes.as_deref().map(hash_bytes);
    if found != change.old_hash {
        return Err(FilesError::Stale { path: change.path.clone(), expected: change.old_hash.clone(), found });
    }
    if old_bytes.is_none() && change.op != RecordOp::Write {
        return Err(FilesError::Missing { path: change.path.clone() });
    }
    if let Some(destination) = &change.destination {
        if exists(&root.join(destination))? {
            return Err(FilesError::Exists { path: destination.clone() });
        }
    }
    Ok(RecordFile {
        op: change.op,
        path: change.path.clone(),
        destination: change.destination.clone(),
        old_content: old_bytes.as_deref().map(to_hex),
        old_hash: change.old_hash.clone(),
        // A Move's record holds its source side, which is absent after the move.
        new_hash: if change.op == RecordOp::Move { None } else { change.new_hash.clone() },
    })
}

/// A dangling symlink counts as existing: create_atomic would refuse it too.
fn exists(path: &Path) -> Result<bool, FilesError> {
    match std::fs::symlink_metadata(path) {
        Ok(_) => Ok(true),
        Err(source) if source.kind() == ErrorKind::NotFound => Ok(false),
        Err(source) => Err(disk_read(path, source)),
    }
}

fn disk_read(path: &Path, source: std::io::Error) -> FilesError {
    FilesError::Disk { path: PathBuf::from(path), action: "read", source }
}
