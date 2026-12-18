use std::ffi::OsString;
use std::path::{Path, PathBuf};

pub(crate) trait Host {
    fn var_os(&self, name: &str) -> Option<OsString>;
    fn is_file(&self, path: &Path) -> bool;
    fn canonicalize(&self, path: &Path) -> std::io::Result<PathBuf>;
    fn is_dir(&self, path: &Path) -> bool;
}
