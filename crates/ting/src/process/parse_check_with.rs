use crate::process::CctingRunner;
use crate::ting_error::TingError;
use std::path::Path;

pub(crate) fn parse_check_with<T>(
    runner: &dyn CctingRunner,
    repo: &Path,
    path: &str,
    content: &[u8],
    parse: impl FnOnce(&str) -> Result<T, TingError>,
) -> Result<T, TingError> {
    parse(&runner.run(repo, "parse-check", &[path], Some(content))?)
}
