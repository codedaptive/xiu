use crate::process::CctingRunner;
use crate::ting_error::TingError;
use std::path::Path;

pub(crate) fn orphaned_by_with<T>(
    runner: &dyn CctingRunner,
    repo: &Path,
    ids: &[&str],
    parse: impl FnOnce(&str) -> Result<T, TingError>,
) -> Result<T, TingError> {
    parse(&runner.run(repo, "orphaned-by", ids, None)?)
}
