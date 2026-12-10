//! Xiu's refactor lane: rename, delete with cascade, move, inline, and each language's import writer.
//! The crate holds the removal of one symbol's lines from a file's content, with its target check.

mod remove_refusal;
mod remove_symbol_lines;
mod removed_symbol;

pub use remove_refusal::RemoveRefusal;
pub use remove_symbol_lines::remove_symbol_lines;
pub use removed_symbol::RemovedSymbol;

#[cfg(test)]
mod remove_refusal_tests;
#[cfg(test)]
mod remove_symbol_lines_tests;
