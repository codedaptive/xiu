use std::ffi::OsStr;
use std::path::{Path, PathBuf};

pub(crate) fn find_on_path(path: &OsStr, names: &[String], is_file: &dyn Fn(&Path) -> bool) -> Option<PathBuf> {
    std::env::split_paths(path)
        .filter(|directory| !directory.as_os_str().is_empty())
        .find_map(|directory| {
            names
                .iter()
                .map(|name| directory.join(name))
                .find(|candidate| is_file(candidate.as_path()))
        })
}
