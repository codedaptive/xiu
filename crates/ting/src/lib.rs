//! The client for docs/spec/SPEC-ting-xiu.md, the only place Xiu talks to Ting (Code Chi Ting, the `ccting`
//! program). It answers whether Ting is available and whether it answers a part of that spec, so the cli can
//! refuse a command that needs Ting with exit 3, and it runs the typed calls of that spec's parts A and B.

mod answers;
mod answers_with;
mod available_with;
mod candidate_names;
mod ccting_args;
mod changed;
mod changed_answer;
mod classify_exit;
mod completeness;
mod completeness_reason;
mod decide;
mod file_hash;
mod file_symbol;
mod file_symbols;
mod find_on_path;
mod found_symbol;
mod is_available;
mod listed_commands;
mod lists_part;
mod locate_ccting;
mod lookup;
mod orphan;
mod orphaned_by;
mod orphaned_by_answer;
mod parse_answer;
mod parse_check;
mod parse_check_answer;
mod parse_lookup;
mod parse_parse_check;
mod parse_symbol;
mod parse_symbols_in;
mod part;
mod part_commands;
mod place_kind;
mod probe_args;
mod probe_exit;
mod reach_kind;
mod reachable;
mod reachable_answer;
mod reached_by;
mod read_help;
mod read_output;
mod reason_kind;
mod reference_place;
mod references;
mod references_answer;
mod refused_path;
mod run_ccting;
mod run_probe;
mod symbol;
mod symbol_answer;
mod symbol_place;
mod symbols_in;
mod symbols_in_answer;
mod syntax_error;
mod ting_error;
mod ting_error_display;
mod wait_error;

pub use answers::answers;
pub use changed::changed;
pub use changed_answer::ChangedAnswer;
pub use completeness::Completeness;
pub use completeness_reason::CompletenessReason;
pub use file_hash::FileHash;
pub use file_symbol::FileSymbol;
pub use file_symbols::FileSymbols;
pub use found_symbol::FoundSymbol;
pub use is_available::is_available;
pub use lookup::Lookup;
pub use orphan::Orphan;
pub use orphaned_by::orphaned_by;
pub use orphaned_by_answer::OrphanedByAnswer;
pub use parse_check::parse_check;
pub use parse_check_answer::ParseCheckAnswer;
pub use part::Part;
pub use place_kind::PlaceKind;
pub use reach_kind::ReachKind;
pub use reachable::reachable;
pub use reachable_answer::ReachableAnswer;
pub use reached_by::ReachedBy;
pub use reason_kind::ReasonKind;
pub use reference_place::ReferencePlace;
pub use references::references;
pub use references_answer::ReferencesAnswer;
pub use refused_path::RefusedPath;
pub use symbol::symbol;
pub use symbol_answer::SymbolAnswer;
pub use symbol_place::SymbolPlace;
pub use symbols_in::symbols_in;
pub use symbols_in_answer::SymbolsInAnswer;
pub use syntax_error::SyntaxError;
pub use ting_error::TingError;

#[cfg(test)]
mod answers_with_tests;
#[cfg(test)]
mod available_with_tests;
#[cfg(test)]
mod candidate_names_tests;
#[cfg(test)]
mod ccting_args_tests;
#[cfg(test)]
mod changed_answer_tests;
#[cfg(test)]
mod classify_exit_tests;
#[cfg(test)]
mod decide_tests;
#[cfg(test)]
mod find_on_path_tests;
#[cfg(test)]
mod listed_commands_tests;
#[cfg(test)]
mod lists_part_tests;
#[cfg(test)]
mod orphaned_by_answer_tests;
#[cfg(test)]
mod parse_answer_tests;
#[cfg(test)]
mod parse_lookup_tests;
#[cfg(test)]
mod parse_parse_check_tests;
#[cfg(test)]
mod parse_symbol_tests;
#[cfg(test)]
mod parse_symbols_in_tests;
#[cfg(test)]
mod part_commands_tests;
#[cfg(test)]
mod probe_args_tests;
#[cfg(test)]
mod reachable_answer_tests;
#[cfg(test)]
mod read_output_tests;
#[cfg(test)]
mod reason_kind_tests;
#[cfg(test)]
mod references_answer_tests;
#[cfg(test)]
mod ting_error_display_tests;
#[cfg(test)]
mod wait_error_tests;
