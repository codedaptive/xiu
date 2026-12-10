// C2 `imports`: the import lines of one file.
use crate::imports_answer::ImportsAnswer;
use crate::parse_answer::parse_answer;
use crate::run_ccting::run_ccting;
use crate::ting_error::TingError;
use std::path::Path;

/// C2: every import line of `file` in `repo`, in file order, with the file's hash.
pub fn imports(repo: &Path, file: &str) -> Result<ImportsAnswer, TingError> {
    parse_answer(&run_ccting(repo, "imports", &[file], None)?)
}
