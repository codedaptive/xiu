use super::classify::classify;
use super::CurrentSide;
use crate::write::is_link::is_link;
use crate::{hash_bytes, link_hash, Disk, FilesError};
use std::path::Path;

pub(crate) fn read_current_side(disk: &dyn Disk, location: &Path, named: &Path) -> Result<CurrentSide, FilesError> {
    if is_link(disk, location) {
        let text = disk.read_link(location).map_err(|source| FilesError::Disk {
            path: named.to_path_buf(), action: "read", source,
        })?;
        return Ok(CurrentSide { bytes: None, hash: Some(link_hash(&text)), link: Some(text) });
    }
    let bytes = classify(named, disk.read(location))?;
    Ok(CurrentSide { hash: bytes.as_deref().map(hash_bytes), bytes, link: None })
}
