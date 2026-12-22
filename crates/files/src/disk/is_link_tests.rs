// codechi:test zit
use super::is_link::is_link;
use crate::{Disk, MemoryDisk};
use std::path::Path;

#[test]
fn is_link_cases() {
    let disk = MemoryDisk::new();
    disk.create_dir(Path::new("/d")).unwrap();
    disk.write_new(Path::new("/d/file"), b"").unwrap();
    disk.create_dir(Path::new("/d/folder")).unwrap();
    disk.symlink(Path::new("/d/file"), Path::new("/d/link")).unwrap();
    disk.symlink(Path::new("/d/gone"), Path::new("/d/dangling")).unwrap();

    for (input, expected) in [
        ("/d/file", false),
        ("/d/folder", false),
        ("/d/link", true),
        ("/d/dangling", true),
        ("/d/missing", false),
    ] {
        assert_eq!(is_link(&disk, Path::new(input)), expected, "{input}");
    }
}
