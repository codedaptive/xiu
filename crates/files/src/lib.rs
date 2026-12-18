//! The hash, reading a file's current bytes, atomic writes, line endings, file errors, the zone-walls check, and the batch record behind batches, recovery and undo.

mod batch;
#[allow(dead_code, unused_imports)]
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
    apply_batch_with_stop, apply_batch_within, done_changes_within, plan_batch_within, plan_recovery_within, plan_undo_within,
    recover_within, undo_batch_within, BatchItem, BatchOutcome, Kept, KeptOp, KeptSide, Recovered,
    RecoveryAction, RecoveryReport, StopHook,
};
pub use eol::{detect_eol, to_eol, Eol};
pub use error::FilesError;
pub use hash::{hash_bytes, hash_file, link_hash};
pub use read::read_current_at;
pub(crate) use read::read_current;
pub use record::{BatchRecord, BatchState, FileChange, RecordFile, RecordOp};
pub use walls::check_walls;
pub use write::{
    check_new_folders, check_target, create_atomic_within, delete_file_within, resolve_path, write_atomic_within,
    TargetOp,
};
pub(crate) use write::delete_file;
