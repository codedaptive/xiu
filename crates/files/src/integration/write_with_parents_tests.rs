// codechi:test zit
use super::scratch_dir::ScratchDir;
use crate::disk::RealDisk;
use crate::write::write_with_parents;
use crate::FilesError;
use std::fs;
use std::io;
use std::path::Path;

#[test]
fn write_with_parents_outcomes() {
    for (name, existing, succeeds) in [
        ("write fails", "none", false),
        ("existing folder and write fails", "folder", false),
        ("write succeeds", "none", true),
        ("parent is a file", "file", true),
    ] {
        let dir = ScratchDir::new();
        fs::create_dir(dir.path().join("in")).unwrap();
        let root = fs::canonicalize(dir.path()).unwrap();
        let a = root.join("in/a");
        let b = root.join("in/a/b");
        match existing {
            "folder" => fs::create_dir(&a).unwrap(),
            "file" => fs::write(&a, b"old").unwrap(),
            _ => {}
        }
        let path = Path::new("in/a/b/new");
        let mut called = false;
        let result = write_with_parents(&RealDisk, &root, Some("in"), path, &[a.clone(), b.clone()], true, |target| {
            called = true;
            assert_eq!(target, root.join("in/a/b/new"), "{name}: resolved target");
            if succeeds {
                fs::write(target, b"new").unwrap();
                Ok(())
            } else {
                Err(FilesError::Disk { path: path.to_path_buf(), action: "write", source: io::Error::other("write failed") })
            }
        });
        match name {
            "write succeeds" => {
                assert_eq!(result.ok(), Some(vec![root.join("in/a"), root.join("in/a/b")]), "{name}: made");
                assert!(called, "{name}: write not called");
                assert_eq!(fs::read(root.join(path)).unwrap(), b"new", "{name}");
            }
            "parent is a file" => {
                assert!(matches!(result, Err(FilesError::Refused { path: ref actual, ref reason, .. }) if actual == path && reason == "is under a file, not a folder"), "{name}: {result:?}");
                assert!(!called, "{name}: write called");
                assert_eq!(fs::read(&a).unwrap(), b"old", "{name}");
                assert!(!b.exists(), "{name}: folder made");
            }
            _ => {
                assert!(matches!(result, Err(FilesError::Disk { path: ref actual, action: "write", ref source }) if actual == path && source.to_string() == "write failed"), "{name}: {result:?}");
                assert!(called, "{name}: write not called");
                assert!(!b.exists(), "{name}: b remains");
                assert_eq!(a.is_dir(), existing == "folder", "{name}: a state");
            }
        }
        assert!(root.join("in").is_dir(), "{name}: in removed");
    }
}

#[cfg(unix)]
#[test]
fn write_with_parents_follows_a_final_link_only_when_asked() {
    use std::os::unix::fs::symlink;

    for (follow, expected) in [(true, "in/real"), (false, "in/link")] {
        let dir = ScratchDir::new();
        fs::create_dir(dir.path().join("in")).unwrap();
        let root = fs::canonicalize(dir.path()).unwrap();
        fs::create_dir(root.join("in/real")).unwrap();
        symlink("real", root.join("in/link")).unwrap();
        let mut target = None;
        write_with_parents(&RealDisk, &root, Some("in"), Path::new("in/link"), &[], follow, |path| {
            target = Some(path.to_path_buf());
            Ok(())
        }).unwrap();
        assert_eq!(target, Some(root.join(expected)), "follow={follow}");
    }
}
