use crate::process::Host;
use crate::process::candidate_names;
use crate::process::find_on_path;
use std::ffi::OsStr;
use std::path::PathBuf;

pub(crate) fn locate_ccting(host: &dyn Host) -> Option<PathBuf> {
    let path = host.var_os("PATH")?;
    find_on_path(
        &path,
        &candidate_names(cfg!(windows), host.var_os("PATHEXT").as_deref().and_then(OsStr::to_str)),
        &|candidate| host.is_file(candidate),
    )
}
