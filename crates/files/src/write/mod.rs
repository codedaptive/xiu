//! Writing a file whole or not at all, creating one or a symlink without clobbering, and deleting one; the
//! `_within` forms first resolve a symlink and check the root and the zone walls.

mod create_atomic;
pub(crate) mod create_atomic_with;
mod create_atomic_within;
pub(crate) mod create_link;
mod delete_file;
mod delete_file_within;
pub(crate) mod resolve_target;
mod write_atomic;
mod write_atomic_within;
pub(crate) mod write_temp;

pub use create_atomic::create_atomic;
pub use create_atomic_within::create_atomic_within;
pub use delete_file::delete_file;
pub use delete_file_within::delete_file_within;
pub use write_atomic::write_atomic;
pub use write_atomic_within::write_atomic_within;
