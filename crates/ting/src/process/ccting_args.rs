use std::ffi::OsString;
use std::path::Path;

pub(crate) fn ccting_args(command: &str, repo: &Path, operands: &[&str]) -> Vec<OsString> {
    [command.into(), "--path".into(), repo.into(), "--json".into()]
        .into_iter()
        .chain(operands.iter().map(OsString::from))
        .collect()
}
