//! restore_side: old bytes written back (folders made as needed), or the file deleted when it was absent before.

mod integration {
    use super::super::{restore_side, Side};
    use crate::scratch_dir_tests::ScratchDir;
    use crate::FilesError;
    use std::fs;
    use std::path::PathBuf;

    /// (name, side path, old bytes, the target's bytes after the restore or the error's short form)
    type Case = (&'static str, &'static str, Option<&'static [u8]>, Result<Option<&'static [u8]>, &'static str>);

    #[test]
    fn restore_side_cases() {
        let cases: [Case; 5] = [
            ("write back over a file", "a.txt", Some(b"old\n"), Ok(Some(b"old\n"))),
            ("write back into a gone folder", "gone/a.txt", Some(b"old\n"), Ok(Some(b"old\n"))),
            ("delete", "a.txt", None, Ok(None)),
            ("delete an absent file", "absent.txt", None, Err("missing")),
            ("parent is a file", "a.txt/b.txt", Some(b"old\n"), Err("disk create the folder for")),
        ];
        for (name, path, old_bytes, expected) in cases {
            let dir = ScratchDir::new();
            fs::write(dir.path().join("a.txt"), b"new\n").unwrap();
            let side = Side { path: PathBuf::from(path), old_hash: None, new_hash: None, old_bytes: old_bytes.map(<[u8]>::to_vec) };
            let target = dir.path().join(path);
            let outcome = match restore_side(dir.path(), &side) {
                Ok(()) => Ok(fs::read(&target).ok()),
                Err(FilesError::Missing { path: at }) if at == target => Err("missing".to_string()),
                Err(FilesError::Disk { path: at, action, .. }) if at == target => Err(format!("disk {action}")),
                Err(other) => Err(format!("{other:?}")),
            };
            assert_eq!(outcome, expected.map(|bytes| bytes.map(<[u8]>::to_vec)).map_err(str::to_string), "{name}");
        }
    }
}
