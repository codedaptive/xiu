use crate::ccting_runner::CctingRunner;
use crate::imports_answer::ImportsAnswer;
use crate::parse_imports::parse_imports;
use crate::ting_error::TingError;
use std::path::Path;

pub(crate) fn imports_with(
    runner: &dyn CctingRunner,
    repo: &Path,
    file: &str,
) -> Result<ImportsAnswer, TingError> {
    parse_imports(&runner.run(repo, "imports", &[file], None)?)
}
