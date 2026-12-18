use crate::live_runner::LiveRunner;
use crate::module_path_answer::ModulePathAnswer;
use crate::ting_error::TingError;
use crate::typed_calls_with::module_path_with;
use std::path::Path;

pub fn module_path(repo: &Path, file: &str, language: &str) -> Result<ModulePathAnswer, TingError> {
    module_path_with(&LiveRunner, repo, file, language)
}
