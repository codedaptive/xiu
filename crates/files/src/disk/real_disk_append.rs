use super::is_link_metadata::is_link_metadata;
use super::no_follow::no_follow;
use std::fs::{self, OpenOptions};
use std::io::{self, ErrorKind, Write};
use std::path::Path;

pub(super) fn real_disk_append(path: &Path, bytes: &[u8]) -> io::Result<()> {
    match fs::symlink_metadata(path) {
        Ok(meta) if is_link_metadata(&meta) => return Err(ErrorKind::InvalidInput.into()),
        Ok(meta) if !meta.is_file() && !meta.is_dir() => return Err(ErrorKind::InvalidInput.into()),
        Err(error) if error.kind() != ErrorKind::NotFound => return Err(error),
        _ => {}
    }
    let mut options = OpenOptions::new();
    options.create(true).append(true);
    no_follow(&mut options);
    let mut file = options.open(path)?;
    #[cfg(windows)]
    if is_link_metadata(&file.metadata()?) {
        return Err(ErrorKind::InvalidInput.into());
    }
    file.write_all(bytes)
}
