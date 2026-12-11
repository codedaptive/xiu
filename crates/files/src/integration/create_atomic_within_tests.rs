use super::scratch_dir_tests::ScratchDir;
use crate::{create_atomic_within, FilesError};
use std::fs;
#[cfg(unix)]
use std::os::unix::fs::symlink;
use std::path::Path;

#[test]
fn create_atomic_within_outcomes() {
    let cases = [
        ("new file inside walls", "in/new", "created"),
        ("path outside walls", "out/new", "walls"),
        #[cfg(unix)]
        ("dangling link", "in/link", "refused"),
    ];
    for (name, input, expected) in cases {
        let root = ScratchDir::new();
        fs::create_dir(root.path().join("in")).unwrap();
        fs::create_dir(root.path().join("out")).unwrap();
        let path = Path::new(input);
        let on_disk = root.path().join(path);
        #[cfg(unix)]
        if name == "dangling link" {
            symlink("missing", &on_disk).unwrap();
        }

        let result = create_atomic_within(root.path(), Some("in"), path, b"new");
        match expected {
            "created" => assert!(result.is_ok(), "{name}: {result:?}"),
            "walls" | "refused" => match result {
                Err(FilesError::Refused { path: refused, reason }) => {
                    assert_eq!(refused, path, "{name}");
                    if expected == "walls" {
                        assert!(reason.starts_with("outside the zone walls: "), "{name}: {reason}");
                    }
                }
                other => panic!("{name}: expected Refused, got {other:?}"),
            },
            _ => unreachable!(),
        }
        match name {
            "new file inside walls" => assert_eq!(fs::read(&on_disk).unwrap(), b"new", "{name}"),
            "path outside walls" => assert!(!on_disk.exists(), "{name}"),
            #[cfg(unix)]
            "dangling link" => {
                assert!(fs::symlink_metadata(&on_disk).unwrap().file_type().is_symlink(), "{name}");
                assert_eq!(fs::read_link(&on_disk).unwrap(), Path::new("missing"), "{name}");
                assert!(!root.path().join("in/missing").exists(), "{name}");
            }
            _ => unreachable!(),
        }
    }
}
