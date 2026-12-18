use super::{Disk, DiskEntry};
use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Debug, Default)]
pub(crate) struct MemoryDisk {}

impl MemoryDisk {
    pub(crate) fn new() -> Self {
        Self::default()
    }
}

fn stub<T>() -> io::Result<T> {
    Err(io::Error::new(io::ErrorKind::Unsupported, "memory disk stub"))
}

impl Disk for MemoryDisk {
    fn read(&self, _: &Path) -> io::Result<Vec<u8>> { stub() }
    fn read_link(&self, _: &Path) -> io::Result<PathBuf> { stub() }
    fn symlink_metadata(&self, _: &Path) -> io::Result<DiskEntry> { stub() }
    fn metadata(&self, _: &Path) -> io::Result<DiskEntry> { stub() }
    fn canonicalize(&self, _: &Path) -> io::Result<PathBuf> { stub() }
    fn read_dir(&self, _: &Path) -> io::Result<Vec<OsString>> { stub() }
    fn create_dir(&self, _: &Path) -> io::Result<()> { stub() }
    fn create_dir_all(&self, _: &Path) -> io::Result<()> { stub() }
    fn remove_dir(&self, _: &Path) -> io::Result<()> { stub() }
    fn remove_file(&self, _: &Path) -> io::Result<()> { stub() }
    fn rename(&self, _: &Path, _: &Path) -> io::Result<()> { stub() }
    fn hard_link(&self, _: &Path, _: &Path) -> io::Result<()> { stub() }
    fn symlink(&self, _: &Path, _: &Path) -> io::Result<()> { stub() }
    fn set_mode(&self, _: &Path, _: u32) -> io::Result<()> { stub() }
    fn write_new(&self, _: &Path, _: &[u8]) -> io::Result<()> { stub() }
}
