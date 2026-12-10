//! The hash, atomic writes, line endings, file errors, and the batch record behind batches, recovery and undo.

mod eol;
mod error;
mod hash;
mod record;
#[cfg(test)]
mod scratch_dir_tests;
mod write;

pub use eol::{detect_eol, to_eol, Eol};
pub use error::FilesError;
pub use hash::{hash_bytes, hash_file};
pub use record::{BatchRecord, BatchState, FileChange, RecordFile, RecordOp};
pub use write::{create_atomic, delete_file, write_atomic};
