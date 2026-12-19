use crate::process::CctingRunner;
use crate::ting_error::TingError;
use std::path::Path;

pub(crate) fn changed_with<T>(
    runner: &dyn CctingRunner,
    repo: &Path,
    paths: &[&str],
    parse: impl FnOnce(&str) -> Result<T, TingError>,
) -> Result<T, TingError> {
    parse(&runner.run(repo, "changed", paths, None)?)
}
