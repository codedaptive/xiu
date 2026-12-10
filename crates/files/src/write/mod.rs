//! Writing a file whole or not at all, creating one without clobbering, and deleting one.

mod create_atomic;
mod delete_file;
mod write_atomic;
mod write_temp;
#[cfg(test)]
mod create_atomic_tests;
#[cfg(test)]
mod delete_file_tests;
#[cfg(test)]
mod write_atomic_tests;
#[cfg(test)]
mod write_temp_tests;

pub use create_atomic::create_atomic;
pub use delete_file::delete_file;
pub use write_atomic::write_atomic;
