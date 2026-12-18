use crate::module_path_answer::ModulePathAnswer;
use crate::parse::parse_module_path;
use crate::process::LiveRunner;
use crate::process::module_path_with;
use crate::ting_error::TingError;
use std::path::Path;

pub fn module_path(repo: &Path, file: &str, language: &str) -> Result<ModulePathAnswer, TingError> {
    module_path_with(&LiveRunner, repo, file, language, parse_module_path)
}
