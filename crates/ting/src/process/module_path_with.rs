use crate::process::CctingRunner;
use crate::ting_error::TingError;
use std::path::Path;

pub(crate) fn module_path_with<T>(
    runner: &dyn CctingRunner,
    repo: &Path,
    file: &str,
    language: &str,
    parse: impl FnOnce(&str) -> Result<T, TingError>,
) -> Result<T, TingError> {
    parse(&runner.run(repo, "module-path", &[file, language], None)?)
}
