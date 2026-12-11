use super::scratch_dir_tests::ScratchDir;
use crate::{delete_file_within, FilesError};
use std::fs;
#[cfg(unix)]
use std::os::unix::fs::symlink;
use std::path::Path;

#[test]
fn delete_file_within_outcomes() {
    let cases = [
        #[cfg(unix)]
        ("link inside root", "in/link", None, "deleted"),
        #[cfg(unix)]
        ("link outside walls", "out/link", Some("in"), "walls"),
        #[cfg(unix)]
        ("dangling folder link", "in/gone/x", None, "refused"),
        ("missing path", "in/missing", None, "missing"),
    ];
    for (name, input, walls, expected) in cases {
        let root = ScratchDir::new();
        fs::create_dir(root.path().join("in")).unwrap();
        fs::create_dir(root.path().join("out")).unwrap();
        let path = Path::new(input);
        let on_disk = root.path().join(path);
        #[cfg(unix)]
        let target = root.path().join("in/target");
        #[cfg(unix)]
        match name {
            "link inside root" | "link outside walls" => {
                fs::write(&target, b"old").unwrap();
                symlink(&target, &on_disk).unwrap();
            }
            "dangling folder link" => symlink(root.path().join("in/nowhere"), root.path().join("in/gone")).unwrap(),
            _ => {}
        }

        let result = delete_file_within(root.path(), walls, path);
        match expected {
            "deleted" => assert!(result.is_ok(), "{name}: {result:?}"),
            "walls" => match result {
                Err(FilesError::Refused { path: refused, reason }) => {
                    assert_eq!(refused, path, "{name}");
                    assert!(reason.starts_with("outside the zone walls: "), "{name}: {reason}");
                }
                other => panic!("{name}: expected Refused, got {other:?}"),
            },
            "refused" => match result {
                Err(FilesError::Refused { path: refused, .. }) => assert_eq!(refused, path, "{name}"),
                other => panic!("{name}: expected Refused, got {other:?}"),
            },
            "missing" => match result {
                Err(FilesError::Missing { path: missing }) => assert_eq!(missing, path, "{name}"),
                other => panic!("{name}: expected Missing, got {other:?}"),
            },
            _ => unreachable!(),
        }
        match name {
            #[cfg(unix)]
            "link inside root" => {
                assert!(fs::symlink_metadata(&on_disk).is_err(), "{name}");
                assert_eq!(fs::read(&target).unwrap(), b"old", "{name}");
            }
            #[cfg(unix)]
            "link outside walls" => {
                assert!(fs::symlink_metadata(&on_disk).unwrap().file_type().is_symlink(), "{name}");
                assert_eq!(fs::read_link(&on_disk).unwrap(), target, "{name}");
                assert_eq!(fs::read(&target).unwrap(), b"old", "{name}");
            }
            #[cfg(unix)]
            "dangling folder link" => assert!(!root.path().join("in/nowhere").exists(), "{name}"),
            "missing path" => assert!(!on_disk.exists(), "{name}"),
            _ => unreachable!(),
        }
    }
}
