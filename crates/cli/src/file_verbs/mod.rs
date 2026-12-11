//! The file verbs, `edit-file` and `write`: checking the path, reading the request, and calling the edits crate to
//! plan and apply the one whole write.

mod check_verb_target;
mod commit_planned;
mod normalise_repo_path;
#[cfg(test)]
mod normalise_repo_path_tests;
mod plain_path;
#[cfg(test)]
mod plain_path_tests;
mod request_json;
#[cfg(test)]
mod request_json_tests;
mod resolve_repo_parent;
mod resolve_repo_path;
mod resolve_verb_target;
mod run_edit_file;
mod run_write;
mod slashed_path;
#[cfg(test)]
mod slashed_path_tests;

pub use check_verb_target::check_verb_target;
pub use commit_planned::commit_planned;
pub use normalise_repo_path::normalise_repo_path;
pub use plain_path::plain_path;
pub use request_json::request_json;
pub use resolve_repo_parent::resolve_repo_parent;
pub use resolve_repo_path::resolve_repo_path;
pub use resolve_verb_target::resolve_verb_target;
pub use run_edit_file::run_edit_file;
pub use run_write::run_write;
pub use slashed_path::slashed_path;
