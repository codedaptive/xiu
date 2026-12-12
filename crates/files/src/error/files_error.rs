//! FilesError: what went wrong reading, writing or deleting a file, and its one-sentence message.

use std::fmt;
use std::path::PathBuf;

#[derive(Debug)]
pub enum FilesError {
    /// The disk or file system failed; the cli maps it to exit 5. `action` is a verb phrase such as "write".
    Disk { path: PathBuf, action: &'static str, source: std::io::Error },
    /// Something was already at a path a create or a batch move was to fill; what was there is left as it was.
    /// `folder` is true when what was there is a folder.
    Exists { path: PathBuf, folder: bool },
    /// The path does not exist.
    Missing { path: PathBuf },
    /// A file's hash is not the one given (cli exit 4). `None` means the file is absent.
    Stale { path: PathBuf, expected: Option<String>, found: Option<String> },
    /// The call is refused (cli exit 1); `reason` names what blocked it. A refused batch, undo or record is left
    /// unchanged; records `recover_within` undid before the refusal stay undone.
    Refused { path: PathBuf, reason: String },
}

impl fmt::Display for FilesError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Disk { path, action, source } => {
                write!(f, "could not {action} {}: {source}", path.display())
            }
            Self::Exists { path, folder: false } => write!(f, "{} already exists", path.display()),
            Self::Exists { path, folder: true } => write!(f, "{} already exists as a folder", path.display()),
            Self::Missing { path } => write!(f, "{} does not exist", path.display()),
            Self::Stale { path, expected, found } => write!(
                f,
                "{} has changed: expected {}, found {}",
                path.display(),
                expected.as_deref().unwrap_or("absent"),
                found.as_deref().unwrap_or("absent"),
            ),
            Self::Refused { path, reason } => write!(f, "{}: {reason}", path.display()),
        }
    }
}
