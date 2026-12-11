//! outside_walls: the paths a pending batch record names outside the zone walls.

use crate::error::slash_path;
use crate::record::{record_sides, BatchRecord};
use crate::walls::check_walls;
use std::path::PathBuf;

/// Every path and destination in `record`, in record order, that check_walls refuses on its "/" form. Empty without
/// walls, and empty when record_sides refuses the record (a path check_batch_path refuses, or any other
/// unreadable entry): recovery refuses that record, rather than keeping it.
pub(crate) fn outside_walls(walls: Option<&str>, record: &BatchRecord) -> Vec<PathBuf> {
    if record_sides(record).is_err() {
        return Vec::new();
    }
    record
        .files
        .iter()
        .flat_map(|file| std::iter::once(&file.path).chain(file.destination.as_ref()))
        .filter(|path| check_walls(walls, &[slash_path(path)]).is_err())
        .cloned()
        .collect()
}
