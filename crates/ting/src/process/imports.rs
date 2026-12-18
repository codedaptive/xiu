use crate::imports_answer::ImportsAnswer;
use crate::parse::parse_imports;
use crate::process::LiveRunner;
use crate::process::imports_with;
use crate::ting_error::TingError;
use std::path::Path;

pub fn imports(repo: &Path, file: &str) -> Result<ImportsAnswer, TingError> {
    imports_with(&LiveRunner, repo, file, parse_imports)
}
