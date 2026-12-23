use super::read_regular::read_regular;
use super::CurrentSide;
use crate::{hash_bytes, link_hash, link_text_on, Disk, FilesError};
use std::path::Path;

pub(crate) fn read_current_side(disk: &dyn Disk, location: &Path, named: &Path) -> Result<CurrentSide, FilesError> {
    if let Some(text) = link_text_on(disk, location, named)? {
        return Ok(CurrentSide { bytes: None, hash: Some(link_hash(&text)), link: Some(text) });
    }
    let bytes = read_regular(disk, location, named)?;
    Ok(CurrentSide { hash: bytes.as_deref().map(hash_bytes), bytes, link: None })
}
