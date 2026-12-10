//! apply_batch: an item that fails on disk puts back the items written before it, drops the record and returns
//! the item's error.

#[cfg(unix)]
mod integration {
    use super::super::{apply_batch, BatchItem};
    use crate::scratch_dir_tests::ScratchDir;
    use crate::FilesError;
    use std::fs;
    use std::os::unix::fs::PermissionsExt;

    const OLD: &str = "01d09d19c2139a46aebfb577780d123d7396e97201bc7ead210a2ebff8239dee"; // "old\n"

    #[test]
    fn apply_batch_cases() {
        let dir = ScratchDir::new();
        let root = dir.path();
        fs::write(root.join("a.txt"), "old\n").unwrap();
        fs::create_dir(root.join("locked")).unwrap();
        fs::write(root.join("locked/b.txt"), "old\n").unwrap();
        // The folder can be read, so every check passes, but no temp file can be made in it to write b.txt.
        fs::set_permissions(root.join("locked"), fs::Permissions::from_mode(0o555)).unwrap();
        let items = [
            BatchItem::Write { path: "a.txt".into(), old_hash: Some(OLD.into()), bytes: b"new\n".to_vec() },
            BatchItem::Write { path: "locked/b.txt".into(), old_hash: Some(OLD.into()), bytes: b"new\n".to_vec() },
        ];
        let outcome = apply_batch(root, b"batch", &items);
        fs::set_permissions(root.join("locked"), fs::Permissions::from_mode(0o755)).unwrap();
        match outcome {
            Err(FilesError::Disk { path, action: "write", .. }) => assert_eq!(path, root.join("locked/b.txt")),
            other => panic!("expected a disk write error, got {other:?}"),
        }
        assert_eq!(fs::read_to_string(root.join("a.txt")).unwrap(), "old\n");
        assert_eq!(fs::read_to_string(root.join("locked/b.txt")).unwrap(), "old\n");
        assert_eq!(fs::read_dir(root.join(".xiu/batches")).unwrap().count(), 0);
    }
}
