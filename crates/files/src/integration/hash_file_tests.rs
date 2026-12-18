// codechi:test zit
use super::scratch_dir::ScratchDir;
use crate::hash_file;
use crate::FilesError;
use std::fs;

#[test]
fn hash_file_outcomes() {
    let dir = ScratchDir::new();
    fs::write(dir.path().join("empty"), b"").unwrap();
    fs::write(dir.path().join("abc"), b"abc").unwrap();
    fs::create_dir(dir.path().join("folder")).unwrap();
    fs::write(dir.path().join("prefix"), b"link:abc").unwrap();
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink("abc", dir.path().join("link")).unwrap();
        std::os::unix::fs::symlink("absent", dir.path().join("dangling")).unwrap();
    }
    let cases = [
        ("prefix", "prefix", "4266fd0c3e8e47f181d1f8e1abe04070a114d810b9b428bd5748da7838f9b062"),
        #[cfg(unix)]
        ("link", "link", "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"),
        #[cfg(unix)]
        ("dangling", "dangling", "missing"),
        ("empty", "empty", "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"),
        ("abc", "abc", "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"),
        ("missing", "absent", "missing"),
        ("folder", "folder", "disk read"),
    ];
    for (name, file, expected) in cases {
        let path = dir.path().join(file);
        let outcome = match hash_file(&path) {
            Ok(hash) => hash,
            Err(FilesError::Missing { path: at }) if at == path => "missing".to_string(),
            Err(FilesError::Disk { path: at, action, .. }) if at == path => format!("disk {action}"),
            Err(other) => format!("{other:?}"),
        };
        assert_eq!(outcome, expected, "{name}");
    }
}
