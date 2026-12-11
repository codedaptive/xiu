//! prepare_batch: refuse a path check_batch_path refuses, or with a fence one outside the root or walls, under a
//! file, or needing a folder above the walls, then recognise a repeat, or check every item against the disk and build
//! the batch's pending record.

use super::{finished_record, BatchItem, BatchOutcome};
use crate::record::{check_batch_path, to_hex};
use crate::record::{BatchRecord, BatchState, FileChange, RecordFile, RecordOp};
use crate::walls::Fence;
use crate::write::link_unsupported::link_unsupported;
use crate::write::check_parents::check_parents;
use crate::write::read_location::read_location;
use crate::write::resolve_target::resolve_target;
use crate::hash::link_hash;
use crate::{hash_bytes, read_current, FilesError, TargetOp};
use std::collections::HashSet;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// Reads only: nothing is written, so a Stale, Missing, Exists or Refused leaves the disk as it was. Every path is
/// checked before the disk is read, so a refused path reads nothing. With a fence every path is also resolved
/// against the root and walls, and its parents checked as apply's forms check them, before any record or file is
/// read, so a path under a file or a folder above the walls is Refused here as apply would refuse it. The repeat
/// check reads each recorded side only after resolving it against the root and walls; the first refusal wins.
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

/// The path's bytes are read once and hashed, so the record keeps exactly the bytes that matched the caller's hash;
/// a Write reads them at read_location followed through a symlink, a Delete or Move at the path's own location.
/// lstat decides what is there: a Delete or Move of a symlink reads the link's own target text instead and gives it
/// to link_hash; the target is never read, so a dangling link counts as present. A regular file is hashed by its
/// bytes, so one whose bytes match old_hash, "link:" and a text included, is that file; no match is Stale.
/// Off Unix a symlink item is Refused: its batch could not make the
/// link again to roll back or undo, and nothing has been written yet. Missing is only for a Delete or Move with
/// nothing at its path.
fn record_file(root: &Path, fence: Option<Fence<'_>>, change: &FileChange) -> Result<RecordFile, FilesError> {
    let location = read_location(root, fence, &change.path, change.op == RecordOp::Write)?;
    let (old_bytes, link) = read_old(&location, change.op)?;
    if cfg!(not(unix)) && link.is_some() {
        return Err(link_unsupported(&change.path));
    }
    let found = match &link {
        Some(text) => Some(link_hash(text)),
        None => old_bytes.as_deref().map(hash_bytes),
    };
    if found != change.old_hash {
        return Err(FilesError::Stale { path: change.path.clone(), expected: change.old_hash.clone(), found });
    }
    if old_bytes.is_none() && link.is_none() && change.op != RecordOp::Write {
        return Err(FilesError::Missing { path: change.path.clone() });
    }
    if let Some(destination) = &change.destination {
        if let Some(folder) = exists(&root.join(destination))? {
            return Err(FilesError::Exists { path: destination.clone(), folder });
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
        link,
    })
}

/// What a path holds before the batch: its bytes (None: absent), or for a Delete or Move of a symlink its target
/// text and no bytes. A Write reads through a link, since it writes through it.
fn read_old(path: &Path, op: RecordOp) -> Result<(Option<Vec<u8>>, Option<PathBuf>), FilesError> {
    let is_link = std::fs::symlink_metadata(path).is_ok_and(|metadata| metadata.file_type().is_symlink());
    if op == RecordOp::Write || !is_link {
        return Ok((read_current(path)?, None));
    }
    let text = std::fs::read_link(path).map_err(|source| disk_read(path, source))?;
    Ok((None, Some(text)))
}

/// None if nothing is there, else whether it is a folder (a link to one is not); a dangling link is something.
fn exists(path: &Path) -> Result<Option<bool>, FilesError> {
    match std::fs::symlink_metadata(path) {
        Ok(metadata) => Ok(Some(metadata.is_dir())),
        Err(source) if source.kind() == ErrorKind::NotFound => Ok(None),
        Err(source) => Err(disk_read(path, source)),
    }
}

fn disk_read(path: &Path, source: std::io::Error) -> FilesError {
    FilesError::Disk { path: PathBuf::from(path), action: "read", source }
}
