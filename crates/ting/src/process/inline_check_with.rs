use crate::process::CctingRunner;
use crate::ting_error::TingError;
use std::path::Path;

pub(crate) fn inline_check_with<T>(
    runner: &dyn CctingRunner,
    repo: &Path,
    id_or_name: &str,
    parse: impl FnOnce(&str) -> Result<T, TingError>,
) -> Result<T, TingError> {
    parse(&runner.run(repo, "inline-check", &[id_or_name], None)?)
}
