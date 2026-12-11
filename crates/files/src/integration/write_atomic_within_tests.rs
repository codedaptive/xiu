use super::scratch_dir_tests::ScratchDir;
use crate::{write_atomic_within, FilesError};
use std::fs;
#[cfg(unix)]
use std::os::unix::fs::symlink;
use std::path::Path;

#[test]
fn write_atomic_within_outcomes() {
    let cases = [
        ("plain file inside walls", "in/plain", Some("in"), "written"),
        #[cfg(unix)]
        ("link inside root", "in/link", None, "written"),
        #[cfg(unix)]
        ("link outside root", "in/link", None, "refused"),
        #[cfg(unix)]
        ("link target outside walls", "in/link", Some("in"), "walls"),
        #[cfg(unix)]
        ("folder link out of walls", "in/dir/new", Some("in"), "walls"),
        #[cfg(unix)]
        ("dangling folder link", "in/gone/new", None, "refused"),
        ("path outside walls", "out/new", Some("in"), "walls"),
        #[cfg(unix)]
        ("parent outside root", "sub/new", None, "refused"),
        #[cfg(unix)]
        ("dangling link", "in/link", None, "refused"),
    ];
    for (name, input, walls, expected) in cases {
        let root = ScratchDir::new();
        #[cfg(unix)]
        let outside = ScratchDir::new();
        fs::create_dir(root.path().join("in")).unwrap();
        fs::create_dir(root.path().join("out")).unwrap();
        let on_disk = root.path().join(input);
        let path = if name == "plain file inside walls" { on_disk.as_path() } else { Path::new(input) };
        #[cfg(unix)]
        let target = match name {
            "link inside root" => Some(root.path().join("in/target")),
            "link outside root" => Some(outside.path().join("target")),
            "link target outside walls" => Some(root.path().join("out/target")),
            "dangling link" => Some(root.path().join("in/missing")),
            _ => None,
        };
        match name {
            "plain file inside walls" => fs::write(&on_disk, b"old").unwrap(),
            #[cfg(unix)]
            "link inside root" | "link outside root" | "link target outside walls" | "dangling link" => {
                let target = target.as_ref().unwrap();
                if name != "dangling link" {
                    fs::write(target, b"old").unwrap();
                }
                symlink(target, &on_disk).unwrap();
            }
            #[cfg(unix)]
            "parent outside root" => symlink(outside.path(), root.path().join("sub")).unwrap(),
            #[cfg(unix)]
            "folder link out of walls" => symlink(root.path().join("out"), root.path().join("in/dir")).unwrap(),
            #[cfg(unix)]
            "dangling folder link" => symlink(root.path().join("in/nowhere"), root.path().join("in/gone")).unwrap(),
            _ => {}
        }

        let result = write_atomic_within(root.path(), walls, path, b"new");
        match expected {
            "written" => assert!(result.is_ok(), "{name}: {result:?}"),
            "refused" | "walls" => match result {
                Err(FilesError::Refused { path: refused, reason }) => {
                    assert_eq!(refused, path, "{name}");
                    if expected == "walls" {
                        assert!(reason.starts_with("outside the zone walls: "), "{name}: {reason}");
                    }
                    match name {
                        "link outside root" => assert_eq!(reason, "outside the repository root: in/link"),
                        "parent outside root" => assert_eq!(reason, "outside the repository root: sub/new"),
                        _ => {}
                    }
                }
                other => panic!("{name}: expected Refused, got {other:?}"),
            },
            _ => unreachable!(),
        }
        match name {
            "plain file inside walls" => assert_eq!(fs::read(&on_disk).unwrap(), b"new", "{name}"),
            "path outside walls" => assert!(!on_disk.exists(), "{name}"),
            #[cfg(unix)]
            "parent outside root" => assert!(!outside.path().join("new").exists(), "{name}"),
            #[cfg(unix)]
            "folder link out of walls" => assert!(!root.path().join("out/new").exists(), "{name}"),
            #[cfg(unix)]
            "dangling folder link" => assert!(!root.path().join("in/nowhere").exists(), "{name}"),
            #[cfg(unix)]
            _ => {
                let target = target.unwrap();
                assert!(fs::symlink_metadata(&on_disk).unwrap().file_type().is_symlink(), "{name}");
                assert_eq!(fs::read_link(&on_disk).unwrap(), target, "{name}");
                if name == "dangling link" {
                    assert!(!target.exists(), "{name}");
                } else {
                    let bytes: &[u8] = if name == "link inside root" { b"new" } else { b"old" };
                    assert_eq!(fs::read(target).unwrap(), bytes, "{name}");
                }
            }
            #[cfg(not(unix))]
            _ => unreachable!(),
        }
    }
}
