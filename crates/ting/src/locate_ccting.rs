// Finds ccting on the real PATH, using PATHEXT for the names on Windows.
use crate::candidate_names::candidate_names;
use crate::find_on_path::find_on_path;
use std::ffi::OsStr;
use std::path::PathBuf;

/// The path of the `ccting` program on PATH, if there is one.
pub(crate) fn locate_ccting() -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    find_on_path(
        &path,
        &candidate_names(cfg!(windows), std::env::var_os("PATHEXT").as_deref().and_then(OsStr::to_str)),
        &|candidate| candidate.is_file(),
    )
}
