//! FilesError as a std error: a Disk error's source is the io error that caused it.

use super::FilesError;

impl std::error::Error for FilesError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Disk { source, .. } => Some(source),
            Self::Exists { .. } | Self::Missing { .. } | Self::Stale { .. } | Self::Refused { .. } => None,
        }
    }
}
