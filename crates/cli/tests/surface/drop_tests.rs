use super::Scratch;
use crate::temp_path::temp_path;
use std::fs;
use std::panic::{catch_unwind, AssertUnwindSafe};

#[test]
fn drop_removes_a_fresh_scratch() {
    let scratch = Scratch::new();
    let root = scratch.root.clone();
    drop(scratch);
    assert!(!root.exists(), "fresh scratch root should be removed");
}

#[test]
fn drop_refuses_a_wrong_prefix() {
    let root = temp_path("ccxiu-droptest-");
    fs::create_dir(&root).unwrap();
    fs::create_dir(root.join("home")).unwrap();
    fs::write(root.join("sentinel"), b"keep").unwrap();
    let scratch = Scratch { repo: root.join("repo"), root: root.clone() };
    let result = catch_unwind(AssertUnwindSafe(move || drop(scratch)));
    let kept = root.is_dir() && fs::read(root.join("sentinel")).ok().as_deref() == Some(b"keep");
    if root.exists() {
        fs::remove_dir_all(&root).unwrap();
    }
    assert!(result.is_err(), "wrong-prefix root must cause a panic");
    assert!(kept, "wrong-prefix root and sentinel must remain");
}

#[cfg(unix)]
#[test]
fn drop_refuses_a_link_root() {
    use std::os::unix::fs::symlink;

    let target = temp_path("ccxiu-droptarget-");
    let root = temp_path("ccxiu-surface-link-");
    fs::create_dir(&target).unwrap();
    fs::create_dir(target.join("home")).unwrap();
    fs::write(target.join("sentinel"), b"keep").unwrap();
    symlink(&target, &root).unwrap();
    let scratch = Scratch { repo: root.join("repo"), root: root.clone() };
    let result = catch_unwind(AssertUnwindSafe(move || drop(scratch)));
    let kept = fs::symlink_metadata(&root).is_ok_and(|m| m.file_type().is_symlink())
        && target.is_dir() && fs::read(target.join("sentinel")).ok().as_deref() == Some(b"keep");
    if fs::symlink_metadata(&root).is_ok() {
        fs::remove_file(&root).unwrap();
    }
    fs::remove_dir_all(&target).unwrap();
    assert!(result.is_err(), "link root must cause a panic");
    assert!(kept, "link, target and sentinel must remain");
}
