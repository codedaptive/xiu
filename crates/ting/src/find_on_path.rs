// Finds the first of several file names in the directories of a PATH value. The file test is passed in so the
// search order can be checked without a real file system.
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

/// The first `dir/name` that `is_file` accepts, directories in PATH order and names in order within each; empty
/// PATH entries are skipped.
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
