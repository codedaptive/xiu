// The argument list of one typed ccting call.
use std::ffi::OsString;
use std::path::Path;

/// `command --path <repo> --json operands...`: the installed `ccting` takes the folder as `--path` (not
/// CLI-SPEC's `--repo`) and answers JSON with `--json`.
pub(crate) fn ccting_args(command: &str, repo: &Path, operands: &[&str]) -> Vec<OsString> {
    [command.into(), "--path".into(), repo.into(), "--json".into()]
        .into_iter()
        .chain(operands.iter().map(OsString::from))
        .collect()
}
