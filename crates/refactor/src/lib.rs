//! Xiu's refactor lane: rename, delete with cascade, move, inline, and each language's import writer.
//! The crate holds the removal of one symbol's lines from a file's content, with its target check, and delete's
//! refusal decision and cascade driver, which take Ting's B2 and B3 answers as data. It also holds rename's pure
//! rewrite: Ting's B1 places, as byte spans, applied to file contents; and the zone-walls check, the one place the
//! CODETEAM_ZONE_WALLS format and its refusal text live. And it holds each language's import writer (Rust, Python):
//! the line edits that make a file import a moved item from its new module, taking Ting's C1 and C2 answers as data;
//! and the target writer: what a move needs to create a target file that does not exist, from C1's answers as data.

mod check_walls;
mod delete;
mod file_places;
mod file_rewrite;
mod imports;
mod line_of;
mod matches_whole_name;
mod order_places;
mod place;
mod place_kind;
mod plan_refusal;
mod refusal;
mod remove_refusal;
mod remove_refusal_display;
mod remove_symbol_lines;
mod removed_symbol;
mod rename_test_name;
mod rewrite_file;
mod rewrite_plan;
mod walls_verdict;

pub use check_walls::check_walls;
pub use delete::{
    Caller, CallerKind, CascadeMode, CascadeOutcome, Decision, ReachAnswers, Reachability, decide_delete,
    delete_cascade,
};
pub use file_places::FilePlaces;
pub use file_rewrite::FileRewrite;
pub use imports::{
    ImportEdit, ImportLine, ImportRefusal, ModuleCrates, ModulePath, ReferenceSite, TargetFacts, TargetFile,
    TargetRefusal, import_edits, plan_target_file, python_import_edits, rust_import_edits,
};
pub use place::Place;
pub use place_kind::PlaceKind;
pub use plan_refusal::PlanRefusal;
pub use refusal::Refusal;
pub use remove_refusal::RemoveRefusal;
pub use remove_symbol_lines::remove_symbol_lines;
pub use removed_symbol::RemovedSymbol;
pub use rewrite_file::rewrite_file;
pub use rewrite_plan::rewrite_plan;
pub use walls_verdict::WallsVerdict;

#[cfg(test)]
mod check_walls_tests;
#[cfg(test)]
mod line_of_tests;
#[cfg(test)]
mod matches_whole_name_tests;
#[cfg(test)]
mod order_places_tests;
#[cfg(test)]
mod remove_refusal_display_tests;
#[cfg(test)]
mod remove_symbol_lines_tests;
#[cfg(test)]
mod rename_test_name_tests;
#[cfg(test)]
mod rewrite_file_tests;
#[cfg(test)]
mod rewrite_plan_tests;
