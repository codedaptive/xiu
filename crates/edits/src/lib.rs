//! edits: one file's change for edit-file and write, planned in memory (docs/spec/SPEC-xiu-surface.md). edit-file
//! finds its old text by exact match; write takes whole content and checks only its base_hash, where `absent`
//! means the file must not exist yet.

mod answer;
mod base_hash;
mod check_base_hash;
mod edit_file_request;
mod eol;
mod file_entry;
mod guard_decision;
mod line_span;
mod lines_changed;
mod outcome;
mod plan_refusal;
mod plan_string_edit;
mod string_edit_plan;
mod write_request;

pub use answer::Answer;
pub use base_hash::BaseHash;
pub use check_base_hash::check_base_hash;
pub use edit_file_request::EditFileRequest;
pub use eol::Eol;
pub use file_entry::FileEntry;
pub use guard_decision::GuardDecision;
pub use line_span::line_span;
pub use lines_changed::LinesChanged;
pub use outcome::Outcome;
pub use plan_refusal::PlanRefusal;
pub use plan_string_edit::plan_string_edit;
pub use string_edit_plan::StringEditPlan;
pub use write_request::WriteRequest;

#[cfg(test)]
mod answer_tests;
#[cfg(test)]
mod base_hash_tests;
#[cfg(test)]
mod check_base_hash_tests;
#[cfg(test)]
mod edit_file_request_tests;
#[cfg(test)]
mod eol_tests;
#[cfg(test)]
mod file_entry_tests;
#[cfg(test)]
mod guard_decision_tests;
#[cfg(test)]
mod line_span_tests;
#[cfg(test)]
mod lines_changed_tests;
#[cfg(test)]
mod outcome_tests;
#[cfg(test)]
mod plan_refusal_tests;
#[cfg(test)]
mod plan_string_edit_tests;
#[cfg(test)]
mod string_edit_plan_tests;
#[cfg(test)]
mod write_request_tests;
