use super::read_regular::read_regular;
use crate::{Disk, FilesError, MemoryDisk};
use std::path::{Path, PathBuf};

#[test]
fn read_regular_cases() {
    let disk = MemoryDisk::new();
    disk.create_dir(Path::new("/repo")).unwrap();
    disk.write_new(Path::new("/repo/file"), b"abc").unwrap();
    for (location, expected) in [
        ("/repo/file", Ok(Some(b"abc".to_vec()))),
        ("/repo/missing", Ok(None)),
        ("/repo", Err(PathBuf::from("named"))),
    ] {
        let actual = read_regular(&disk, Path::new(location), Path::new("named")).map_err(|error| match error {
            FilesError::Disk { path, action: "read", .. } => path,
            other => panic!("{location}: unexpected error: {other:?}"),
        });
        assert_eq!(actual, expected, "{location}");
    }
}
