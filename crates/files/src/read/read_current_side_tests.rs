// codechi:test zit
use super::{read_current_side, CurrentSide};
use crate::disk::MemoryDisk;
use crate::{hash_bytes, link_hash, Disk, FilesError};
use std::io::ErrorKind;
use std::path::Path;

#[test]
fn read_current_side_cases() {
    let disk = MemoryDisk::new();
    let root = Path::new("/repo");
    disk.create_dir(root).unwrap();
    disk.create_dir(&root.join("folder")).unwrap();
    disk.write_new(&root.join("file"), b"payload").unwrap();
    disk.symlink(Path::new("file"), &root.join("link")).unwrap();
    for (name, expected) in [
        ("file", Ok(CurrentSide {
            bytes: Some(b"payload".to_vec()), link: None, hash: Some(hash_bytes(b"payload")),
        })),
        ("link", Ok(CurrentSide {
            bytes: None, link: Some("file".into()), hash: Some(link_hash(Path::new("file"))),
        })),
        ("missing", Ok(CurrentSide { bytes: None, link: None, hash: None })),
        ("folder", Err(ErrorKind::IsADirectory)),
    ] {
        let named = Path::new(name);
        let actual = read_current_side(&disk, &root.join(name), named).map_err(|error| match error {
            FilesError::Disk { path, action, source } => {
                assert_eq!(path, named, "{name}");
                assert_eq!(action, "read", "{name}");
                source.kind()
            }
            other => panic!("{name}: {other:?}"),
        });
        assert_eq!(actual, expected, "{name}");
    }
}
