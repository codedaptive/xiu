// codechi:test zit
//! create_atomic_with: after a good link, failure to remove the temp still returns Ok and leaves the temp under
//! .<name>.xiu-tmp-<pid>-<n>.

use super::scratch_dir_tests::ScratchDir;
use crate::write::create_atomic_with::create_atomic_with;
use std::fs;
use std::io;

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
