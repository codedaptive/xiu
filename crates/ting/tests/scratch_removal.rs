// codechi:test zit
#[path = "support/remove_scratch.rs"]
mod remove_scratch;

use remove_scratch::remove_scratch;
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static NEXT: AtomicUsize = AtomicUsize::new(0);

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let count = NEXT.fetch_add(1, Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!("ting-removal-{}-{nanos}-{count}", std::process::id()));
        fs::create_dir(&root).unwrap();
        Self(root)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn scratch_removal_refuses_mismatched_paths_and_non_directories() {
    for case in ["different_created", "wrong_parent", "file"] {
        let scratch = Scratch::new();
        let root = &scratch.0;
        let created = root.join("created");
        let path = match case {
            "different_created" => {
                fs::create_dir(&created).unwrap();
                let other = root.join("other");
                fs::create_dir(&other).unwrap();
                fs::write(created.join("keep"), "created").unwrap();
                fs::write(other.join("keep"), "other").unwrap();
                other
            }
            "wrong_parent" => {
                fs::create_dir(&created).unwrap();
                let nested = created.join("nested");
                fs::create_dir(&nested).unwrap();
                fs::write(nested.join("keep"), "nested").unwrap();
                nested
            }
            "file" => {
                fs::write(&created, "file").unwrap();
                created.clone()
            }
            _ => unreachable!(),
        };
        let expected_created = if case == "wrong_parent" { &path } else { &created };
        let error = remove_scratch(root, expected_created, &path).unwrap_err();
        assert!(error.contains(&path.display().to_string()), "{case}: {error}");
        assert!(path.exists(), "{case}: path removed");
        assert!(created.exists(), "{case}: created removed");
        match case {
            "different_created" => {
                assert_eq!(fs::read_to_string(created.join("keep")).unwrap(), "created");
                assert_eq!(fs::read_to_string(path.join("keep")).unwrap(), "other");
            }
            "wrong_parent" => assert_eq!(fs::read_to_string(path.join("keep")).unwrap(), "nested"),
            "file" => assert_eq!(fs::read_to_string(&path).unwrap(), "file"),
            _ => unreachable!(),
        }
    }
}

#[cfg(unix)]
#[test]
fn scratch_removal_refuses_symlink_without_removing_target() {
    let scratch = Scratch::new();
    let target = scratch.0.join("target");
    let path = scratch.0.join("link");
    fs::create_dir(&target).unwrap();
    fs::write(target.join("keep"), "target").unwrap();
    std::os::unix::fs::symlink(&target, &path).unwrap();

    let error = remove_scratch(&scratch.0, &path, &path).unwrap_err();
    assert!(error.contains(&path.display().to_string()), "{error}");
    assert!(fs::symlink_metadata(&path).unwrap().file_type().is_symlink());
    assert!(target.is_dir());
    assert_eq!(fs::read_to_string(target.join("keep")).unwrap(), "target");
}

#[test]
fn scratch_removal_refuses_live_writer() {
    let scratch = Scratch::new();
    let path = scratch.0.join("repo");
    let index = path.join(".ccting");
    fs::create_dir_all(&index).unwrap();
    fs::write(index.join("writer.pid"), std::process::id().to_string()).unwrap();

    let error = remove_scratch(&scratch.0, &path, &path).unwrap_err();
    assert!(error.contains("writer.pid"), "{error}");
    assert!(path.is_dir());
    assert!(index.join("writer.pid").is_file());
}

#[cfg(unix)]
#[test]
fn scratch_removal_refuses_open_index_file() {
    let scratch = Scratch::new();
    let path = scratch.0.join("repo");
    let index = path.join(".ccting");
    fs::create_dir_all(&index).unwrap();
    let open_file = fs::File::create(index.join("index.db")).unwrap();

    let error = remove_scratch(&scratch.0, &path, &path).unwrap_err();
    assert!(error.contains(".ccting"), "{error}");
    assert!(path.is_dir());
    assert!(index.join("index.db").is_file());
    drop(open_file);
}

#[test]
fn scratch_removal_removes_without_live_writer() {
    for case in ["no_index", "dead_writer"] {
        let scratch = Scratch::new();
        let path = scratch.0.join("repo");
        fs::create_dir(&path).unwrap();
        if case == "dead_writer" {
            let mut child = Command::new(std::env::current_exe().unwrap())
                .arg("--list")
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .unwrap();
            let pid = child.id();
            assert!(child.wait().unwrap().success());
            fs::create_dir(path.join(".ccting")).unwrap();
            fs::write(path.join(".ccting/writer.pid"), pid.to_string()).unwrap();
        }

        assert!(remove_scratch(&scratch.0, &path, &path).is_ok(), "{case}");
        assert!(!path.exists(), "{case}: path retained");
    }
}
