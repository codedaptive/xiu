// codechi:test zit
use super::scratch_dir::ScratchDir;
use crate::{
    apply_batch_with_stop_on, check_target, create_atomic_within, current_hash_within,
    delete_file_within, hash_file, plan_batch_on, read_current, read_current_at, read_within,
    write_atomic_within, BatchItem, Disk, FilesError, RealDisk, TargetOp,
};
use std::fmt::Debug;
use std::os::unix::{fs::{symlink, FileTypeExt}, net::UnixDatagram};
use std::path::Path;
use std::process::Command;

fn socket() -> (ScratchDir, UnixDatagram) {
    let dir = ScratchDir::new();
    let socket = UnixDatagram::bind(dir.path().join("socket")).unwrap();
    (dir, socket)
}

fn refused<T: Debug>(result: Result<T, FilesError>, expected: &Path) {
    match result {
        Err(FilesError::Refused { path, reason }) => {
            assert_eq!(path, expected);
            assert_eq!(reason, "is not a regular file");
        }
        other => panic!("expected refusal for {expected:?}, got {other:?}"),
    }
}

#[test]
fn read_current_socket() {
    let (dir, _socket) = socket();
    let path = dir.path().join("socket");
    refused(read_current(&RealDisk, &path), &path);
}

#[test]
fn read_current_at_socket_and_link() {
    let (dir, _socket) = socket();
    symlink("socket", dir.path().join("link")).unwrap();
    for name in ["socket", "link"] {
        let path = Path::new(name);
        refused(read_current_at(dir.path(), path), path);
    }
}

#[test]
fn read_current_at_fifo() {
    use std::fs::OpenOptions;
    use std::sync::mpsc::{self, RecvTimeoutError};
    use std::thread;
    use std::time::Duration;

    let dir = ScratchDir::new();
    let fifo = dir.path().join("fifo");
    assert!(Command::new("mkfifo").arg(&fifo).status().unwrap().success());

    let root = dir.path().to_path_buf();
    let (tx, rx) = mpsc::channel();
    let reader = thread::spawn(move || {
        let _ = tx.send(read_current_at(&root, Path::new("fifo")));
    });
    let timeout = Duration::from_secs(10);
    match rx.recv_timeout(timeout) {
        Ok(result) => {
            reader.join().unwrap();
            refused(result, Path::new("fifo"));
        }
        Err(RecvTimeoutError::Timeout) => {
            thread::spawn(move || drop(OpenOptions::new().write(true).open(&fifo)));
            if rx.recv_timeout(timeout).is_ok() {
                reader.join().unwrap();
            }
            panic!("read_current_at blocked on a FIFO instead of refusing it as not a regular file");
        }
        Err(RecvTimeoutError::Disconnected) => panic!("FIFO reader exited without a result"),
    }
}

#[test]
fn read_within_socket() {
    let (dir, _socket) = socket();
    refused(read_within(&RealDisk, dir.path(), None, Path::new("socket")), Path::new("socket"));
}

#[test]
fn current_hash_within_socket() {
    let (dir, _socket) = socket();
    refused(current_hash_within(&RealDisk, dir.path(), None, Path::new("socket")), Path::new("socket"));
}

#[test]
fn hash_file_socket() {
    let (dir, _socket) = socket();
    let path = dir.path().join("socket");
    refused(hash_file(&path), &path);
}

#[test]
fn write_atomic_within_socket() {
    let (dir, _socket) = socket();
    refused(write_atomic_within(dir.path(), None, Path::new("socket"), b"new"), Path::new("socket"));
    assert!(std::fs::symlink_metadata(dir.path().join("socket")).unwrap().file_type().is_socket());
}

#[test]
fn check_target_write_socket() {
    let (dir, _socket) = socket();
    refused(check_target(dir.path(), None, Path::new("socket"), TargetOp::Write), Path::new("socket"));
}

#[test]
fn append_socket() {
    let (dir, _socket) = socket();
    let error = RealDisk.append(&dir.path().join("socket"), b"new").unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
    assert!(std::fs::symlink_metadata(dir.path().join("socket")).unwrap().file_type().is_socket());
}

#[test]
fn create_atomic_within_socket_exists() {
    let (dir, _socket) = socket();
    let result = create_atomic_within(dir.path(), None, Path::new("socket"), b"new");
    assert!(matches!(result, Err(FilesError::Exists { path, folder: false }) if path == Path::new("socket")));
    assert!(std::fs::symlink_metadata(dir.path().join("socket")).unwrap().file_type().is_socket());
}

#[test]
fn delete_file_within_socket() {
    let (dir, _socket) = socket();
    delete_file_within(dir.path(), None, Path::new("socket")).unwrap();
    assert!(std::fs::symlink_metadata(dir.path().join("socket")).is_err());
}

fn batch_cases() -> [BatchItem; 3] {
    [
        BatchItem::Write { path: "socket".into(), old_hash: None, bytes: b"new".to_vec() },
        BatchItem::Delete { path: "socket".into(), old_hash: None },
        BatchItem::Move { path: "socket".into(), destination: "destination".into(), old_hash: None },
    ]
}

macro_rules! batch_test {
    ($name:ident, $call:expr) => {
        #[test]
        fn $name() {
            let mut failed = Vec::new();
            for item in batch_cases() {
                let name = format!("{item:?}");
                if std::panic::catch_unwind(|| {
                    let (dir, _socket) = socket();
                    refused(($call)(dir.path(), &[item]), Path::new("socket"));
                    assert!(!dir.path().join(".xiu").exists());
                    assert!(!dir.path().join("destination").exists());
                    assert!(std::fs::symlink_metadata(dir.path().join("socket")).unwrap().file_type().is_socket());
                }).is_err() {
                    failed.push(name);
                }
            }
            assert!(failed.is_empty(), "failed rows: {failed:?}");
        }
    };
}

batch_test!(plan_batch_within_socket, |root: &Path, items: &[BatchItem]| {
    plan_batch_on(&RealDisk, root, None, b"batch", items)
});
batch_test!(apply_batch_with_stop_socket, |root: &Path, items: &[BatchItem]| {
    apply_batch_with_stop_on(&RealDisk, root, None, b"batch", items, None)
});
