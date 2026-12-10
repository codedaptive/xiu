//! The content hash: SHA-256 in lowercase hex, of bytes in hand or of a file on disk.

mod hash_bytes;
mod hash_file;
#[cfg(test)]
mod hash_bytes_tests;
#[cfg(test)]
mod hash_file_tests;

pub use hash_bytes::hash_bytes;
pub use hash_file::hash_file;
