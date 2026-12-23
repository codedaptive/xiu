use crate::{FilesError, RefusedWhy};
use std::path::Path;

pub(crate) fn link_unsupported(path: &Path) -> FilesError {
    FilesError::refused_as(path, "cannot restore a link on this platform", RefusedWhy::OffUnix)
}
