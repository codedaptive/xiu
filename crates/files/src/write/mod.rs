//! Writing a file whole or not at all, creating one or a symlink without clobbering, and deleting one; the
//! `_within` forms first resolve a symlink, check the root, the zone walls and what is at the path, and, for Write
//! and Create, make missing parent folders; `check_target` gives the answer they would give without writing, and
//! `check_new_folders` whether the folders a write would make lie inside the walls.

pub(crate) mod check_missing_walls;
mod check_new_folders;
pub(crate) mod check_parents;
mod check_target;
pub(crate) mod climb_up;
#[cfg(test)]
mod climb_up_tests;
mod create_atomic;
pub(crate) mod create_atomic_made;
pub(crate) mod create_atomic_with;
mod create_atomic_within;
pub(crate) mod create_link;
pub(crate) mod create_link_within;
mod delete_file;
mod delete_file_within;
pub(crate) mod found_at;
pub(crate) mod link_text_location;
pub(crate) mod link_unsupported;
pub(crate) mod locate;
pub(crate) mod missing_folders;
pub(crate) mod outside_root;
#[cfg(test)]
mod outside_root_tests;
pub(crate) mod prepare_target;
pub(crate) mod read_location;
mod resolve_path;
pub(crate) mod resolve_target;
mod target_op;
pub(crate) mod under_a_file;
pub(crate) mod write_atomic;
pub(crate) mod write_atomic_made;
mod write_atomic_within;
pub(crate) mod write_temp;
mod write_with_parents;

pub use check_new_folders::check_new_folders;
pub use check_target::check_target;
pub use create_atomic_within::create_atomic_within;
pub use delete_file_within::delete_file_within;
pub use resolve_path::resolve_path;
pub use target_op::TargetOp;
pub use write_atomic_within::write_atomic_within;
pub(crate) use delete_file::delete_file;
pub(crate) use write_with_parents::write_with_parents;
