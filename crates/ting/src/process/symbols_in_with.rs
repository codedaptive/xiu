use crate::process::CctingRunner;
use crate::ting_error::TingError;
use std::path::Path;

pub(crate) fn symbols_in_with<T>(
    runner: &dyn CctingRunner,
    repo: &Path,
    file: &str,
    parse: impl FnOnce(&str) -> Result<T, TingError>,
) -> Result<T, TingError> {
    parse(&runner.run(repo, "symbols-in", &[file], None)?)
}
