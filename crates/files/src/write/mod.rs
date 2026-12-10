//! Writing a file whole or not at all, creating one without clobbering, and deleting one.

mod create_atomic;
pub(crate) mod create_atomic_with;
mod delete_file;
mod write_atomic;
pub(crate) mod write_temp;

pub use create_atomic::create_atomic;
pub use delete_file::delete_file;
pub use write_atomic::write_atomic;
