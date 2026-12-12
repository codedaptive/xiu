//! remove_made_folders: remove the folders a rolled-back batch made, deepest first.

use std::fs;
use std::path::PathBuf;

/// Removes each folder in `made`, the folders the batch itself made, deepest first: `made` is in creation order
/// (shallowest first), and this walks it in reverse. Folders that were already there before the batch are never in
/// `made`, so they are never touched. A folder that is not empty is kept: it holds something the batch did not put
/// there, so it is not the batch's to remove. Errors are ignored for the same reason, and because the error the
/// caller reports is the one that stopped the batch.
pub(crate) fn remove_made_folders(made: &[PathBuf]) {
    for folder in made.iter().rev() {
        let _ = fs::remove_dir(folder);
    }
}
