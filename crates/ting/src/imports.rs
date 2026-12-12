// C2 `imports`: the import lines of one file.
use crate::imports_answer::ImportsAnswer;
use crate::parse_imports::parse_imports;
use crate::run_ccting::run_ccting;
use crate::ting_error::TingError;
use std::path::Path;

/// C2: every import line of `file` in `repo`, in file order, with the file's hash; stale, with no imports, when
/// Ting's index of the file is behind the disk; not found, with no imports, when Ting has none for the file (outside
/// the repo, or no readable regular file); unsupported for a file in a language Ting has no import rules for.
pub fn imports(repo: &Path, file: &str) -> Result<ImportsAnswer, TingError> {
    parse_imports(&run_ccting(repo, "imports", &[file], None)?)
}
