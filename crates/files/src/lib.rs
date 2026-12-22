mod batch;
mod disk;
mod eol;
mod error;
mod hash;
#[cfg(test)]
mod integration;
mod read;
mod record;
mod repo_path;
mod walls;
mod write;

pub use batch::{
    apply_batch_with_stop, apply_batch_with_stop_on, done_changes_on, done_changes_within,
    finished_batch_within, plan_batch_on, plan_batch_within, plan_recovery_within, plan_undo_within,
    recover_within, undo_batch_within, BatchItem, BatchOutcome, Kept, KeptOp, KeptSide, Recovered,
    RecoveryAction, RecoveryReport, StopHook,
};
pub use eol::{detect_eol, to_eol, Eol};
pub use disk::{Disk, DiskEntry, EntryKind, RealDisk};
#[cfg(any(test, feature = "test-support"))]
pub use disk::MemoryDisk;
pub use error::FilesError;
pub use hash::{hash_bytes, hash_file, link_hash, link_text_on};
pub use read::{current_hash_within, read_current_at, read_current_at_on, read_within, CurrentFile};
pub(crate) use read::read_current;
pub use record::{BatchRecord, BatchState, FileChange, RecordFile, RecordOp};
pub use repo_path::{
    leads_out_reason, normalise_repo_path, plain_path, resolve_repo_parent_on, resolve_repo_path_on,
};
pub use walls::check_walls;
pub use write::{
    check_new_folders, check_new_folders_on, check_target, check_target_on,
    create_atomic_within, create_atomic_within_on, delete_file_within,
    resolve_path, resolve_path_on, write_atomic_within, write_atomic_within_on, TargetOp,
};
pub(crate) use write::delete_file;
