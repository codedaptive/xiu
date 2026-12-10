// C1 `module-path`: the module path a file has in its language.
use crate::module_path_answer::ModulePathAnswer;
use crate::parse_module_path::parse_module_path;
use crate::run_ccting::run_ccting;
use crate::ting_error::TingError;
use std::path::Path;

/// C1: the module path of `file` in `repo` read as `language` (`rust`, `python`), with its crate and parent module
/// file; not found when Ting gives the file no module path (no module declaration reaches it, or it is indexed as
/// another language); unsupported for a language Ting has no rules for.
pub fn module_path(repo: &Path, file: &str, language: &str) -> Result<ModulePathAnswer, TingError> {
    parse_module_path(&run_ccting(repo, "module-path", &[file, language], None)?)
}
