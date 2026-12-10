use files::{create_atomic, detect_eol, hash_bytes, hash_file, to_eol, write_atomic, FilesError};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

struct ScratchDir(PathBuf);

impl ScratchDir {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "xiu-atomic-eol-{}-{}-{}",
            std::process::id(),
            SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos(),
            NEXT_DIR.fetch_add(1, Ordering::Relaxed),
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for ScratchDir {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[cfg(unix)]
struct RestorePermissions(PathBuf, fs::Permissions);

#[cfg(unix)]
impl Drop for RestorePermissions {
    fn drop(&mut self) {
        fs::set_permissions(&self.0, self.1.clone()).unwrap();
    }
}

#[test]
fn atomic_eol_edit_preserves_file_line_endings_and_hash() {
    let cases = [
        (
            "crlf file, lf edit",
            "fn a() {\r\n    1\r\n}\r\n",
            "    1\n",
            "    2\n",
            &b"fn a() {\r\n    2\r\n}\r\n"[..],
        ),
        (
            "lf file, crlf edit",
            "fn a() {\n    1\n}\n",
            "    1\r\n",
            "    2\r\n",
            &b"fn a() {\n    2\n}\n"[..],
        ),
    ];
    for (name, original, old, new, expected) in cases {
        let dir = ScratchDir::new();
        let path = dir.path().join("source.rs");
        fs::write(&path, original.as_bytes()).unwrap();
        let text = fs::read_to_string(&path).unwrap();
        let eol = detect_eol(&text);
        let edited = text.replace(&to_eol(old, eol), &to_eol(new, eol));
        write_atomic(&path, edited.as_bytes()).unwrap();
        assert_eq!(fs::read(&path).unwrap(), expected, "{name}");
        assert_eq!(hash_file(&path).unwrap(), hash_bytes(expected), "{name}");
    }
}

#[cfg(unix)]
#[test]
fn atomic_eol_write_read_only_directory_leaves_original_and_no_temp() {
    use std::os::unix::fs::PermissionsExt;

    let dir = ScratchDir::new();
    let path = dir.path().join("target");
    fs::write(&path, b"original bytes\n").unwrap();
    let permissions = fs::metadata(dir.path()).unwrap().permissions();
    let _restore = RestorePermissions(dir.path().to_path_buf(), permissions);
    fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o555)).unwrap();

    assert!(matches!(write_atomic(&path, b"replacement"), Err(FilesError::Disk { .. })));
    assert_eq!(fs::read(&path).unwrap(), b"original bytes\n");
    let entries: Vec<_> = fs::read_dir(dir.path()).unwrap().map(|entry| entry.unwrap().file_name()).collect();
    assert_eq!(entries, [std::ffi::OsString::from("target")]);
}

#[test]
fn atomic_eol_write_directory_target_leaves_no_temp() {
    let dir = ScratchDir::new();
    let target = dir.path().join("target");
    fs::create_dir(&target).unwrap();

    assert!(matches!(write_atomic(&target, b"replacement"), Err(FilesError::Disk { .. })));
    assert!(target.is_dir());
    let entries: Vec<_> = fs::read_dir(dir.path()).unwrap().map(|entry| entry.unwrap().file_name()).collect();
    assert_eq!(entries, [std::ffi::OsString::from("target")]);
}

#[test]
fn atomic_eol_create_respects_existing_files_and_creates_new_files() {
    for (name, exists) in [("existing", true), ("new", false)] {
        let dir = ScratchDir::new();
        let target = dir.path().join("target");
        if exists {
            fs::write(&target, b"original bytes\n").unwrap();
            assert!(matches!(create_atomic(&target, b"new bytes\n"), Err(FilesError::Exists { .. })), "{name}");
            assert_eq!(fs::read(&target).unwrap(), b"original bytes\n", "{name}");
        } else {
            create_atomic(&target, b"new bytes\n").unwrap();
            assert_eq!(fs::read(&target).unwrap(), b"new bytes\n", "{name}");
        }
        let entries: Vec<_> = fs::read_dir(dir.path()).unwrap().map(|entry| entry.unwrap().file_name()).collect();
        assert_eq!(entries, [std::ffi::OsString::from("target")], "{name}");
    }
}
