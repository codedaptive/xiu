//! The file verbs, `edit-file` and `write`: checking the path, reading the request, working out the change on the
//! file's current bytes, the parse check through Code Chi Ting, and the one whole write.

mod char_count;
#[cfg(test)]
mod char_count_tests;
mod commit_planned;
mod live_ting;
mod normalise_repo_path;
#[cfg(test)]
mod normalise_repo_path_tests;
mod parse_gate;
#[cfg(test)]
mod parse_gate_tests;
mod pass_guard;
mod plan_edit_file;
#[cfg(test)]
mod plan_edit_file_tests;
mod plan_write;
#[cfg(test)]
mod plan_write_tests;
mod planned_write;
mod read_current;
mod refusal;
mod request_json;
#[cfg(test)]
mod request_json_tests;
mod resolve_repo_path;
mod run_edit_file;
mod run_write;
mod ting_client;

pub use char_count::char_count;
pub use commit_planned::commit_planned;
pub use live_ting::LiveTing;
pub use normalise_repo_path::normalise_repo_path;
pub use parse_gate::parse_gate;
pub use plan_edit_file::plan_edit_file;
pub use plan_write::plan_write;
pub use planned_write::PlannedWrite;
pub use read_current::read_current;
pub use refusal::Refusal;
pub use request_json::request_json;
pub use resolve_repo_path::resolve_repo_path;
pub use run_edit_file::run_edit_file;
pub use run_write::run_write;
pub use ting_client::TingClient;
