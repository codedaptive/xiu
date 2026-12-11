//! create_atomic: a new target gets the bytes; an existing one is left as it was; no temp is left in these cases.
//! After a good link, failure to remove the temp still returns Ok and leaves it under .<name>.xiu-tmp-<pid>-<n>.

use super::scratch_dir_tests::ScratchDir;
use crate::create_atomic;
use crate::write::create_atomic_with::create_atomic_with;
use crate::FilesError;
use std::fs;
use std::io;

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
            Err(FilesError::Exists { path, folder: false }) if path == target => "exists".to_string(),
            Err(FilesError::Disk { path, action, .. }) if path == target => format!("disk {action}"),
            Err(other) => format!("{other:?}"),
        };
        assert_eq!(outcome, expected, "{name}");
        assert_eq!(fs::read(&target).unwrap_or_default(), on_disk, "{name}");
        let left: Vec<_> = fs::read_dir(dir.path()).unwrap().map(|entry| entry.unwrap().file_name()).collect();
        assert!(left.iter().all(|entry| !entry.to_string_lossy().contains(".xiu-tmp-")), "{name}: {left:?}");
    }
}

#[test]
fn create_atomic_onto_folder_says_folder() {
    let dir = ScratchDir::new();
    let target = dir.path().join("target");
    fs::create_dir(&target).unwrap();

    let result = create_atomic(&target, b"new bytes\n");
    assert!(matches!(&result, Err(FilesError::Exists { path, folder: true }) if path == &target), "{result:?}");
    assert!(target.is_dir());
    assert!(fs::read_dir(dir.path()).unwrap().all(|entry| !entry.unwrap().file_name().to_string_lossy().contains(".xiu-tmp-")));
}

#[test]
fn create_atomic_keeps_target_when_temp_removal_fails() {
    let dir = ScratchDir::new();
    let target = dir.path().join("target");
    let mut removed = None;
    let result = create_atomic_with(&target, b"new bytes\n", |path| {
        removed = Some(path.to_path_buf());
        Err(io::Error::other("removal failed"))
    });

    assert!(result.is_ok());
    assert_eq!(fs::read(&target).unwrap(), b"new bytes\n");
    let entries: Vec<_> = fs::read_dir(dir.path()).unwrap().map(|entry| entry.unwrap().path()).collect();
    assert_eq!(entries.len(), 2);
    assert!(entries.contains(&target));
    let temp = entries.iter().find(|path| *path != &target).unwrap();
    let name = temp.file_name().unwrap().to_str().unwrap();
    let prefix = format!(".target.xiu-tmp-{}-", std::process::id());
    let suffix = name.strip_prefix(&prefix).unwrap();
    assert!(!suffix.is_empty() && suffix.bytes().all(|byte| byte.is_ascii_digit()));
    assert_eq!(Some(temp), removed.as_ref());
}
