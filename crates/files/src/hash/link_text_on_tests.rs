// codechi:test zit
use super::link_text_on;
use crate::{Disk, MemoryDisk};
use std::path::Path;

#[test]
fn link_text_on_cases() {
    let disk = MemoryDisk::new();
    disk.write_new(Path::new("/file"), b"data").unwrap();
    disk.symlink(Path::new("file"), Path::new("/link")).unwrap();
    for (name, expected) in [("link", Some("file")), ("file", None), ("missing", None)] {
        let actual = link_text_on(&disk, &Path::new("/").join(name), Path::new(name)).unwrap();
        assert_eq!(actual.as_deref(), expected.map(Path::new), "{name}");
    }
}
