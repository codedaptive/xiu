//! The Disk interface, the hash, reading a file's current bytes and hash within the walls, atomic writes, line endings, file errors, the zone-walls check, and the batch record behind batches, recovery and undo.

mod batch;
mod disk;
mod eol;
mod error;
mod hash;
#[cfg(test)]
mod integration;
mod read;
mod record;
mod walls;
mod write;

pub use batch::{
    apply_batch_with_stop, done_changes_within, finished_batch_within, plan_batch_within,
    plan_recovery_within, plan_undo_within,
    recover_within, undo_batch_within, BatchItem, BatchOutcome, Kept, KeptOp, KeptSide, Recovered,
    RecoveryAction, RecoveryReport, StopHook,
};
pub use eol::{detect_eol, to_eol, Eol};
pub use disk::{Disk, DiskEntry, EntryKind, RealDisk};
#[cfg(any(test, feature = "test-support"))]
pub use disk::MemoryDisk;
pub use error::FilesError;
pub use hash::{hash_bytes, hash_file, link_hash};
pub use read::{current_hash_within, read_current_at, read_within, CurrentFile};
pub(crate) use read::read_current;
pub use record::{BatchRecord, BatchState, FileChange, RecordFile, RecordOp};
pub use walls::check_walls;
pub use write::{
    check_new_folders, check_target, create_atomic_within, create_atomic_within_on, delete_file_within,
    resolve_path, resolve_path_on, write_atomic_within, write_atomic_within_on, TargetOp,
};
pub(crate) use write::delete_file;
