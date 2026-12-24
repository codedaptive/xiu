// codechi:test zit
#[path = "support/remove_scratch/pid_listed.rs"]
mod pid_listed;
#[path = "support/remove_scratch.rs"]
mod remove_scratch;
#[path = "support/remove_scratch/tasklist_alive.rs"]
mod tasklist_alive;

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
    #[cfg(unix)]
    let is_root = {
        let uid = Command::new("id").arg("-u").output().unwrap();
        assert!(uid.status.success());
        String::from_utf8(uid.stdout).unwrap().trim() == "0"
    };
    let cases = [
        ("own_pid", std::process::id()),
        #[cfg(unix)]
        ("pid_1", 1),
    ];
    for (case, pid) in cases {
        let scratch = Scratch::new();
        let path = scratch.0.join("repo");
        let index = path.join(".ccting");
        fs::create_dir_all(&index).unwrap();
        fs::write(index.join("writer.pid"), pid.to_string()).unwrap();

        let error = remove_scratch(&scratch.0, &path, &path).expect_err(&format!("{case}: folder removed"));
        assert!(path.is_dir(), "{case}: folder removed");
        assert!(index.join("writer.pid").is_file(), "{case}: writer.pid removed");
        if case == "own_pid" {
            assert!(error.contains("is alive"), "{case}: {error}");
        }
        #[cfg(unix)]
        if case == "pid_1" {
            if is_root {
                assert!(error.contains("is alive"), "{case}: {error}");
            } else {
                assert!(error.contains("kill -0 1 failed"), "{case}: {error}");
                assert!(error.contains("Operation not permitted"), "{case}: {error}");
            }
        }
    }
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
    assert!(error.contains("index.db"), "{error}");
    assert!(path.is_dir());
    assert!(index.join("index.db").is_file());
    drop(open_file);
}

#[cfg(windows)]
#[test]
fn scratch_removal_refuses_open_index_file_on_windows() {
    use std::os::windows::fs::OpenOptionsExt;

    let scratch = Scratch::new();
    let path = scratch.0.join("repo");
    let index = path.join(".ccting");
    fs::create_dir_all(&index).unwrap();
    fs::write(path.join("keep"), "keep").unwrap();
    let open_file = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .share_mode(0x1 | 0x2)
        .open(index.join("index.db"))
        .unwrap();

    let error = remove_scratch(&scratch.0, &path, &path).unwrap_err();
    assert!(error.contains(&path.display().to_string()), "{error}");
    assert!(error.contains("folder kept"), "{error}");
    assert!(path.is_dir());
    assert!(index.join("index.db").is_file());
    assert_eq!(fs::read_to_string(path.join("keep")).unwrap(), "keep");
    let entries: Vec<_> = fs::read_dir(&scratch.0).unwrap().map(|entry| entry.unwrap().file_name()).collect();
    assert_eq!(entries, [std::ffi::OsString::from("repo")]);
    drop(open_file);
}

#[cfg(windows)]
#[test]
fn scratch_removal_keeps_aside_when_delete_fails() {
    let scratch = Scratch::new();
    let path = scratch.0.join("repo");
    let aside = scratch.0.join("repo.removing");
    fs::create_dir(&path).unwrap();
    fs::write(path.join("keep"), "keep").unwrap();

    let error = remove_scratch::remove_scratch_with(&scratch.0, &path, &path, |folder| {
        if folder.ends_with("repo.removing") {
            Err(std::io::Error::other("injected"))
        } else {
            Ok(())
        }
    })
    .unwrap_err();
    assert!(error.contains("folder kept"), "{error}");
    assert!(error.contains(&aside.display().to_string()), "{error}");
    assert!(error.contains("injected"), "{error}");
    assert!(aside.is_dir());
    assert_eq!(fs::read_to_string(aside.join("keep")).unwrap(), "keep");
    assert!(!path.exists());
}

#[test]
fn scratch_removal_decides_tasklist_alive() {
    let rows = [
        ("exact", true, "\"ting.exe\",\"1234\",\"Console\",\"1\",\"10,000 K\"\r\n", "", 1234, Ok(true)),
        ("prefix_12", true, "\"ting.exe\",\"1234\",\"Console\",\"1\",\"10,000 K\"\r\n", "", 12, Ok(false)),
        ("prefix_123", true, "\"ting.exe\",\"1234\",\"Console\",\"1\",\"10,000 K\"\r\n", "", 123, Ok(false)),
        ("longer", true, "\"ting.exe\",\"1234\",\"Console\",\"1\",\"10,000 K\"\r\n", "", 12345, Ok(false)),
        ("info", true, "INFO: No tasks are running which match the specified criteria.\r\n", "", 12, Ok(false)),
        ("localized_info", true, "INFORMATIONS : Aucune tâche en service ne correspond aux critères spécifiés.\r\n", "", 1, Ok(false)),
        ("second_line", true, "\"a.exe\",\"7\",\"Console\",\"1\",\"1 K\"\r\n\"b.exe\",\"1234\",\"Console\",\"1\",\"1 K\"\r\n", "", 1234, Ok(true)),
        ("image_name", true, "\"1234.exe\",\"99\",\"Console\",\"1\",\"1 K\"\r\n", "", 1234, Ok(false)),
        ("empty", true, "", "", 1, Ok(false)),
        ("failed_exit", false, "\"ting.exe\",\"1234\",\"Console\",\"1\",\"10,000 K\"\r\n", "ERROR: Access denied.", 1234, Err("Access denied")),
    ];
    for (case, success, stdout, stderr, pid, expected) in rows {
        let actual = tasklist_alive::tasklist_alive(success, stdout, stderr, pid);
        match expected {
            Ok(alive) => assert_eq!(actual, Ok(alive), "{case}"),
            Err(detail) => {
                let error = actual.expect_err(&format!("{case}: tasklist failure ignored"));
                assert!(error.contains("failed"), "{case}: {error}");
                assert!(error.contains(detail), "{case}: {error}");
            }
        }
    }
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
