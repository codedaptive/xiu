//! The content hash: SHA-256 in lowercase hex, of bytes in hand, a file on disk, or "link:" and a link's target text.

mod hash_bytes;
mod hash_file;
mod link_hash;
#[cfg(test)]
mod hash_bytes_tests;
#[cfg(test)]
mod link_hash_tests;

pub use hash_bytes::hash_bytes;
pub use hash_file::hash_file;
pub use link_hash::link_hash;
