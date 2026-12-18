use crate::candidate_names::candidate_names;
use crate::find_on_path::find_on_path;
use crate::host::Host;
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
