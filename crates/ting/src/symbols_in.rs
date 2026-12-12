// A2 `symbols-in`: every symbol in one file, with its lines.
use crate::parse_symbols_in::parse_symbols_in;
use crate::run_ccting::run_ccting;
use crate::symbols_in_answer::SymbolsInAnswer;
use crate::ting_error::TingError;
use std::path::Path;

/// A2: every symbol in `file` (relative to `repo`) with its lines and the file's hash, stale with only the disk
/// hash when the file changed since Ting indexed it, or not found.
pub fn symbols_in(repo: &Path, file: &str) -> Result<SymbolsInAnswer, TingError> {
    parse_symbols_in(&run_ccting(repo, "symbols-in", &[file], None)?)
}
