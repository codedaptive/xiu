//! batches_folder: where the batch records really live, `.xiu/batches` under the root, held to the root.

use crate::write::resolve_target::resolve_target;
use crate::FilesError;
use std::path::{Path, PathBuf};

/// `.xiu/batches` is resolved through any symlink at `.xiu` or `batches` and must lie inside the root; the zone walls
/// do not apply, since the records are Xiu's own bookkeeping. A link out of the root, or a dangling one, is Refused.
pub(crate) fn batches_folder(root: &Path) -> Result<PathBuf, FilesError> {
    resolve_target(root, None, Path::new(".xiu/batches"), true)
}
