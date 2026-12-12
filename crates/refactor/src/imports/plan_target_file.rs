// The target writers' language dispatch.

use super::python_target_file::python_target_file;
use super::rust_target_file::rust_target_file;
use super::{TargetFacts, TargetFile, TargetRefusal};

/// What a move needs to create a target file that does not exist, by the file's language. The language names are
/// C1's `<language>` argument, lower case: `rust` and `python`; any other is refused. Nothing is written: the caller
/// applies a Rust answer's `parent_edit` to the parent file and creates the new file (and a Python answer's
/// `__init__.py`) in one batch.
pub fn plan_target_file(language: &str, facts: &TargetFacts<'_>) -> Result<TargetFile, TargetRefusal> {
    match language {
        "rust" => rust_target_file(facts),
        "python" => Ok(python_target_file(facts)),
        _ => Err(TargetRefusal::UnsupportedLanguage {
            language: language.to_string(),
        }),
    }
}
