use crate::imports_answer::ImportsAnswer;
use crate::live_runner::LiveRunner;
use crate::ting_error::TingError;
use crate::typed_calls_with::imports_with;
use std::path::Path;

pub fn imports(repo: &Path, file: &str) -> Result<ImportsAnswer, TingError> {
    imports_with(&LiveRunner, repo, file)
}
