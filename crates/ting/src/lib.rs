mod client;
mod call_site;
mod changed_answer;
mod completeness;
mod completeness_reason;
mod file_hash;
mod file_imports;
mod file_module_path;
mod file_symbol;
mod file_symbols;
mod found_symbol;
mod import_line;
mod imports_answer;
mod inline_check_answer;
mod inline_check_lookup;
mod inline_param;
mod inline_verdict;
mod lookup;
mod module_path_answer;
mod orphan;
mod orphaned_by_answer;
mod parse;
mod parse_check_answer;
mod place_kind;
mod process;
mod reach_kind;
mod reachable_answer;
mod reached_by;
mod reason_kind;
mod reference_place;
mod references_answer;
mod refusal_reason;
mod refused_path;
mod stale_hash;
mod symbol_answer;
mod symbol_place;
mod symbols_in_answer;
mod syntax_error;
mod ting_error;
mod ting_error_display;

pub use call_site::CallSite;
pub use changed_answer::ChangedAnswer;
pub use completeness::Completeness;
pub use completeness_reason::CompletenessReason;
pub use file_hash::FileHash;
pub use file_imports::FileImports;
pub use file_module_path::FileModulePath;
pub use file_symbol::FileSymbol;
pub use file_symbols::FileSymbols;
pub use found_symbol::FoundSymbol;
pub use import_line::ImportLine;
pub use imports_answer::ImportsAnswer;
pub use inline_check_answer::InlineCheckAnswer;
pub use inline_check_lookup::InlineCheckLookup;
pub use inline_param::InlineParam;
pub use inline_verdict::InlineVerdict;
pub use lookup::Lookup;
pub use module_path_answer::ModulePathAnswer;
pub use orphan::Orphan;
pub use orphaned_by_answer::OrphanedByAnswer;
pub use parse_check_answer::ParseCheckAnswer;
pub use place_kind::PlaceKind;
pub use reach_kind::ReachKind;
pub use reachable_answer::ReachableAnswer;
pub use reached_by::ReachedBy;
pub use reason_kind::ReasonKind;
pub use reference_place::ReferencePlace;
pub use references_answer::ReferencesAnswer;
pub use refusal_reason::RefusalReason;
pub use refused_path::RefusedPath;
pub use symbol_answer::SymbolAnswer;
pub use symbol_place::SymbolPlace;
pub use symbols_in_answer::SymbolsInAnswer;
pub use syntax_error::SyntaxError;
pub use ting_error::TingError;
pub use client::{LiveTing, Part, Ting, answers};
#[cfg(feature = "test-support")]
pub use client::{CONTRACT_REPO, FakeTing, ting_contract};
pub use process::{
    changed, imports, inline_check, module_path, orphaned_by, parse_check, reachable, references,
    symbol, symbols_in,
};
#[cfg(feature = "test-support")]
pub use process::{TeardownReport, teardown_state_dir};

#[cfg(test)]
mod changed_answer_tests;
#[cfg(test)]
mod inline_check_answer_tests;
#[cfg(test)]
mod orphaned_by_answer_tests;
#[cfg(test)]
mod reachable_answer_tests;
#[cfg(test)]
mod references_answer_tests;
#[cfg(test)]
mod ting_error_display_tests;
