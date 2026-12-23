use super::race::Race;
use super::race_disk::RaceDisk;
use files::{Disk, DiskEntry, EntryKind};
use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};

impl Disk for RaceDisk {
    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        if path == self.target && matches!(self.race, Race::ReadError) {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        self.inner.read(path)
    }

    fn metadata(&self, path: &Path) -> io::Result<DiskEntry> {
        let mut entry = self.inner.metadata(path)?;
        if path == self.target && matches!(self.race, Race::OtherEntry) {
            entry.kind = EntryKind::Other;
        }
        Ok(entry)
    }

    fn symlink_metadata(&self, path: &Path) -> io::Result<DiskEntry> {
        self.inner.symlink_metadata(path)
    }

    fn read_link(&self, path: &Path) -> io::Result<PathBuf> {
        self.inner.read_link(path)
    }

    fn canonicalize(&self, path: &Path) -> io::Result<PathBuf> {
        self.inner.canonicalize(path)
    }

    fn read_dir(&self, path: &Path) -> io::Result<Vec<OsString>> {
        self.inner.read_dir(path)
    }

    fn create_dir(&self, path: &Path) -> io::Result<()> {
        self.inner.create_dir(path)
    }

    fn create_dir_all(&self, path: &Path) -> io::Result<()> {
        self.inner.create_dir_all(path)
    }

    fn remove_dir(&self, path: &Path) -> io::Result<()> {
        self.inner.remove_dir(path)
    }

    fn remove_file(&self, path: &Path) -> io::Result<()> {
        self.inner.remove_file(path)
    }

    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        self.inner.rename(from, to)
    }

    fn hard_link(&self, original: &Path, link: &Path) -> io::Result<()> {
        self.inner.hard_link(original, link)
    }

    fn symlink(&self, text: &Path, link: &Path) -> io::Result<()> {
        self.inner.symlink(text, link)
    }

    fn set_mode(&self, path: &Path, mode: u32) -> io::Result<()> {
        self.inner.set_mode(path, mode)
    }

    fn write_new(&self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        self.inner.write_new(path, bytes)
    }

    fn append(&self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        self.inner.append(path, bytes)
    }
}
