//! outside_walls: the paths a pending batch record names outside the zone walls.

use crate::error::slash_path;
use crate::record::{check_batch_path, BatchRecord};
use crate::walls::check_walls;
use std::path::PathBuf;

/// Every path and destination in `record`, in record order, that check_walls refuses on its "/" form. Empty without
/// walls, and empty when any path or destination is one check_batch_path refuses: recovery refuses that record
/// whole, as a root refusal, rather than keeping it.
pub(crate) fn outside_walls(walls: Option<&str>, record: &BatchRecord) -> Vec<PathBuf> {
    let paths: Vec<&PathBuf> =
        record.files.iter().flat_map(|file| std::iter::once(&file.path).chain(file.destination.as_ref())).collect();
    if paths.iter().any(|path| check_batch_path(path).is_err()) {
        return Vec::new();
    }
    paths.into_iter().filter(|path| check_walls(walls, &[slash_path(path)]).is_err()).cloned().collect()
}
