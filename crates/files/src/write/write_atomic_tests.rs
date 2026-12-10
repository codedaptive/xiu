//! write_atomic: new and existing targets get the bytes; failures leave the target as it was and no temp.

use super::write_atomic::write_atomic;
use crate::scratch_dir_tests::ScratchDir;
use crate::FilesError;
use std::fs;

#[test]
fn write_atomic_outcomes() {
    let cases = [
        ("new file", "target", "nothing", "written new bytes\n"),
        ("existing file", "target", "file", "written new bytes\n"),
        ("folder missing", "absent/target", "nothing", "disk write"),
        ("target is a folder", "target", "folder", "disk rename onto"),
    ];
    for (name, file, existing, expected) in cases {
        let dir = ScratchDir::new();
        let target = dir.path().join(file);
        match existing {
            "file" => fs::write(&target, b"old bytes\n").unwrap(),
            "folder" => fs::create_dir(&target).unwrap(),
            _ => {}
        }
        let outcome = match write_atomic(&target, b"new bytes\n") {
            Ok(()) => format!("written {}", String::from_utf8(fs::read(&target).unwrap()).unwrap()),
            Err(FilesError::Disk { path, action, .. }) if path == target => format!("disk {action}"),
            Err(other) => format!("{other:?}"),
        };
        assert_eq!(outcome, expected, "{name}");
        assert_eq!(existing == "folder", target.is_dir(), "{name}");
        let left: Vec<_> = fs::read_dir(dir.path()).unwrap().map(|entry| entry.unwrap().file_name()).collect();
        assert!(left.iter().all(|entry| !entry.to_string_lossy().contains(".xiu-tmp-")), "{name}: {left:?}");
    }
}

#[cfg(unix)]
#[test]
fn write_atomic_keeps_the_target_mode() {
    use std::os::unix::fs::PermissionsExt;

    let dir = ScratchDir::new();
    let target = dir.path().join("script.sh");
    fs::write(&target, b"echo old\n").unwrap();
    fs::set_permissions(&target, fs::Permissions::from_mode(0o755)).unwrap();

    write_atomic(&target, b"echo new\n").unwrap();
    assert_eq!(fs::read(&target).unwrap(), b"echo new\n");
    assert_eq!(fs::metadata(&target).unwrap().permissions().mode() & 0o777, 0o755);
}
