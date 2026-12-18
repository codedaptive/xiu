use crate::record::Side;
use crate::write::resolve_target::resolve_target;
use crate::FilesError;
use std::path::Path;

pub(crate) fn resolve_sides(root: &Path, walls: Option<&str>, sides: &[Side]) -> Result<(), FilesError> {
    for side in sides {
        resolve_target(root, walls, &side.path, !side.link_hashed)?;
    }
    Ok(())
}
