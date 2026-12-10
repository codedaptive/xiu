//! edits: plans each one-file change in memory (docs/spec/SPEC-xiu-surface.md): edit replaces a symbol's span
//! from Ting, checked against its old source; edit-file finds its old text by exact match; write takes whole content
//! checked against its base_hash. The edit-file and write plans run Ting's parse check, and a planned write is
//! applied atomically through the files crate, then Ting is told of the change (A4).

mod answer;
mod applied;
mod apply;
mod base_hash;
mod char_count;
mod check_base_hash;
mod edit_file_request;
mod edit_symbol_request;
mod eol;
mod eol_label;
mod file_entry;
mod file_refusal;
mod guard_decision;
mod hash_only;
mod line_span;
mod lines_changed;
mod live_ting;
mod outcome;
mod parse_gate;
mod pass_guard;
mod plan_edit_file;
mod plan_refusal;
mod plan_string_edit;
mod plan_symbol_edit;
mod plan_write;
mod planned_write;
mod read_current;
mod string_edit_plan;
mod symbol_refusal;
mod tell_ting;
mod ting_client;
mod write_request;

pub use answer::Answer;
pub use applied::Applied;
pub use apply::apply;
pub use base_hash::BaseHash;
pub use check_base_hash::check_base_hash;
pub use edit_file_request::EditFileRequest;
pub use edit_symbol_request::EditSymbolRequest;
pub use eol::Eol;
pub use file_entry::FileEntry;
pub use file_refusal::FileRefusal;
pub use guard_decision::GuardDecision;
pub use line_span::line_span;
pub use lines_changed::LinesChanged;
pub use live_ting::LiveTing;
pub use outcome::Outcome;
pub use plan_edit_file::plan_edit_file;
pub use plan_refusal::PlanRefusal;
pub use plan_string_edit::plan_string_edit;
pub use plan_symbol_edit::plan_symbol_edit;
pub use plan_write::plan_write;
pub use planned_write::PlannedWrite;
pub use read_current::read_current;
pub use string_edit_plan::StringEditPlan;
pub use symbol_refusal::SymbolRefusal;
pub use ting_client::TingClient;
pub use write_request::WriteRequest;

#[cfg(test)]
mod answer_tests;
#[cfg(test)]
mod base_hash_tests;
#[cfg(test)]
mod char_count_tests;
#[cfg(test)]
mod check_base_hash_tests;
#[cfg(test)]
mod edit_file_request_tests;
#[cfg(test)]
mod edit_symbol_request_tests;
#[cfg(test)]
mod eol_label_tests;
#[cfg(test)]
mod eol_tests;
#[cfg(test)]
mod fake_ting;
#[cfg(test)]
mod file_entry_tests;
#[cfg(test)]
mod guard_decision_tests;
#[cfg(test)]
mod hash_only_tests;
#[cfg(test)]
mod line_span_tests;
#[cfg(test)]
mod lines_changed_tests;
#[cfg(test)]
mod outcome_tests;
#[cfg(test)]
mod parse_gate_tests;
#[cfg(test)]
mod plan_edit_file_tests;
#[cfg(test)]
mod plan_refusal_tests;
#[cfg(test)]
mod plan_string_edit_tests;
#[cfg(test)]
mod plan_symbol_edit_tests;
#[cfg(test)]
mod plan_write_tests;
#[cfg(test)]
mod string_edit_plan_tests;
#[cfg(test)]
mod symbol_refusal_tests;
#[cfg(test)]
mod tell_ting_tests;
#[cfg(test)]
mod write_request_tests;
