//! batches_folder: where the batch records really live, `.xiu/batches` under the root, held to the root.

use crate::walls::Fence;
use crate::write::resolve_target::resolve_target;
use crate::FilesError;
use std::path::{Path, PathBuf};

/// With a fence, `.xiu/batches` is resolved through any symlink at `.xiu` or `batches` and must lie inside the root;
/// the zone walls do not apply, since the records are Xiu's own bookkeeping. A link out of the root, or a dangling
/// one, is Refused. Without a fence (the deprecated unfenced forms) the folder is `root/.xiu/batches` as written,
/// unchecked.
pub(crate) fn batches_folder(root: &Path, fence: Option<Fence<'_>>) -> Result<PathBuf, FilesError> {
    match fence {
        Some(_) => resolve_target(root, None, Path::new(".xiu/batches"), true),
        None => Ok(root.join(".xiu").join("batches")),
    }
}
