//! FilesError: what went wrong reading, writing or deleting a file, and its one-sentence message.

use std::fmt;
use std::path::PathBuf;

#[derive(Debug)]
pub enum FilesError {
    /// The disk or file system failed; the cli maps it to exit 5. `action` is a verb phrase such as "write".
    Disk { path: PathBuf, action: &'static str, source: std::io::Error },
    /// create_atomic: the target already exists; nothing was written.
    Exists { path: PathBuf },
    /// The path does not exist.
    Missing { path: PathBuf },
}

impl fmt::Display for FilesError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Disk { path, action, source } => {
                write!(f, "could not {action} {}: {source}", path.display())
            }
            Self::Exists { path } => write!(f, "{} already exists", path.display()),
            Self::Missing { path } => write!(f, "{} does not exist", path.display()),
        }
    }
}
