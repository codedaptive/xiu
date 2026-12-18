mod hash_bytes;
mod hash_file;
mod hash_file_on;
mod link_hash;
#[cfg(test)]
mod hash_bytes_tests;
#[cfg(test)]
mod link_hash_tests;

pub use hash_bytes::hash_bytes;
pub use hash_file::hash_file;
pub use link_hash::link_hash;

pub(crate) use hash_file_on::hash_file_on;
