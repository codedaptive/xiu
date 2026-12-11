use super::outside_root::outside_root;
use crate::FilesError;
use std::path::{Path, PathBuf};

pub(crate) fn climb_up(
    root: &Path,
    canonical_root: &Path,
    path: &Path,
    location: &mut PathBuf,
) -> Result<(), FilesError> {
    if location == canonical_root {
        return Err(outside_root(root, canonical_root, path));
    }
    location.pop();
    Ok(())
}
