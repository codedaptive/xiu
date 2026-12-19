use crate::process::Host;
use std::collections::{HashMap, HashSet};
use std::ffi::OsString;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

pub(crate) struct StandInHost {
    pub(crate) vars: HashMap<&'static str, OsString>,
    pub(crate) files: HashSet<PathBuf>,
    pub(crate) root: Result<PathBuf, ErrorKind>,
    pub(crate) directory: bool,
}

impl Host for StandInHost {
    fn var_os(&self, name: &str) -> Option<OsString> {
        self.vars.get(name).cloned()
    }

    fn is_file(&self, path: &Path) -> bool {
        self.files.contains(path)
    }

    fn canonicalize(&self, _: &Path) -> std::io::Result<PathBuf> {
        self.root.clone().map_err(Into::into)
    }

    fn is_dir(&self, path: &Path) -> bool {
        self.directory && self.root.as_deref() == Ok(path)
    }
}
