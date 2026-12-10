//! create_atomic: a new target gets the bytes; an existing one is left as it was; no temp is left in these cases.

use super::create_atomic::create_atomic;
use crate::scratch_dir_tests::ScratchDir;
use crate::FilesError;
use std::fs;

#[test]
fn create_atomic_outcomes() {
    let cases = [
        ("new file", "target", None, "created", &b"new bytes\n"[..]),
        ("existing file", "target", Some(&b"old bytes\n"[..]), "exists", &b"old bytes\n"[..]),
        ("folder missing", "absent/target", None, "disk write", &b""[..]),
    ];
    for (name, file, existing, expected, on_disk) in cases {
        let dir = ScratchDir::new();
        let target = dir.path().join(file);
        if let Some(bytes) = existing {
            fs::write(&target, bytes).unwrap();
        }
        let outcome = match create_atomic(&target, b"new bytes\n") {
            Ok(()) => "created".to_string(),
            Err(FilesError::Exists { path }) if path == target => "exists".to_string(),
            Err(FilesError::Disk { path, action, .. }) if path == target => format!("disk {action}"),
            Err(other) => format!("{other:?}"),
        };
        assert_eq!(outcome, expected, "{name}");
        assert_eq!(fs::read(&target).unwrap_or_default(), on_disk, "{name}");
        let left: Vec<_> = fs::read_dir(dir.path()).unwrap().map(|entry| entry.unwrap().file_name()).collect();
        assert!(left.iter().all(|entry| !entry.to_string_lossy().contains(".xiu-tmp-")), "{name}: {left:?}");
    }
}
