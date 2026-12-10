//! The hash, reading a file's current bytes, atomic writes, line endings and file errors.

mod eol;
mod error;
mod hash;
#[cfg(test)]
mod integration;
mod read;
mod write;

pub use eol::{detect_eol, to_eol, Eol};
pub use error::FilesError;
pub use hash::{hash_bytes, hash_file};
pub use read::read_current;
pub use write::{create_atomic, delete_file, write_atomic};
