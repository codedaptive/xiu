//! current_hash: a file's hash, None when absent, a Disk error when it cannot be read.

mod integration {
    use super::super::current_hash;
    use crate::scratch_dir_tests::ScratchDir;
    use crate::FilesError;
    use std::fs;

    #[test]
    fn current_hash_cases() {
        let cases = [
            ("file", "file", Ok(Some("01d09d19c2139a46aebfb577780d123d7396e97201bc7ead210a2ebff8239dee"))),
            ("absent", "nothing", Ok(None)),
            ("a folder", "folder", Err("disk read")),
        ];
        for (name, existing, expected) in cases {
            let dir = ScratchDir::new();
            let path = dir.path().join("a.txt");
            match existing {
                "file" => fs::write(&path, b"old\n").unwrap(),
                "folder" => fs::create_dir(&path).unwrap(),
                _ => {}
            }
            let outcome = current_hash(&path).map_err(|error| match error {
                FilesError::Disk { action, .. } => format!("disk {action}"),
                other => format!("{other:?}"),
            });
            assert_eq!(outcome, expected.map(|hash| hash.map(str::to_string)).map_err(str::to_string), "{name}");
        }
    }
}
