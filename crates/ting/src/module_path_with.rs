use crate::ccting_runner::CctingRunner;
use crate::module_path_answer::ModulePathAnswer;
use crate::parse_module_path::parse_module_path;
use crate::ting_error::TingError;
use std::path::Path;

pub(crate) fn module_path_with(
    runner: &dyn CctingRunner,
    repo: &Path,
    file: &str,
    language: &str,
) -> Result<ModulePathAnswer, TingError> {
    parse_module_path(&runner.run(repo, "module-path", &[file, language], None)?)
}
