use crate::disk::Disk;
use crate::record::Side;
use crate::write::resolve_target::resolve_target;
use crate::FilesError;
use std::path::Path;

pub(crate) fn resolve_sides(
    disk: &dyn Disk,
    root: &Path,
    walls: Option<&str>,
    sides: &[Side],
) -> Result<(), FilesError> {
    for side in sides {
        resolve_target(disk, root, walls, &side.path, !side.link_hashed)?;
    }
    Ok(())
}
