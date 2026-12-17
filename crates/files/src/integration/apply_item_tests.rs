// codechi:test zit
//! apply_item: a create in a new folder, a replace, a move into a new folder and a delete, each new folder handed
//! back in `made`; a create onto a file and a move without its old bytes are refused.

use crate::batch::{apply_item, BatchItem};
use crate::walls::Fence;
use super::scratch_dir_tests::ScratchDir;
use crate::FilesError;
use std::fs;
use std::path::PathBuf;

const OLD: &str = "01d09d19c2139a46aebfb577780d123d7396e97201bc7ead210a2ebff8239dee"; // "old\n"
const FILES: [&str; 3] = ["a.txt", "sub/new.txt", "sub/b.txt"];

fn write(path: &str, old_hash: Option<&str>) -> BatchItem {
    BatchItem::Write { path: path.into(), old_hash: old_hash.map(str::to_string), bytes: b"new\n".to_vec() }
}

#[test]
fn apply_item_cases() {
    let moved = BatchItem::Move { path: "a.txt".into(), destination: "sub/b.txt".into(), old_hash: Some(OLD.into()) };
    let deleted = BatchItem::Delete { path: "a.txt".into(), old_hash: Some(OLD.into()) };
    let old: Option<&[u8]> = Some(b"old\n");
    let cases = [
        ("create", write("sub/new.txt", None), None, Ok(()), [Some("old\n"), Some("new\n"), None], Some("sub")),
        ("replace", write("a.txt", Some(OLD)), old, Ok(()), [Some("new\n"), None, None], None),
        ("move", moved.clone(), old, Ok(()), [None, None, Some("old\n")], Some("sub")),
        ("delete", deleted, old, Ok(()), [None, None, None], None),
        ("create onto a file", write("a.txt", None), None, Err("exists a.txt"), [Some("old\n"), None, None], None),
        ("move without bytes", moved, None, Err("missing a.txt"), [Some("old\n"), None, None], None),
    ];
    for (name, item, old_bytes, expected, end, folder) in cases {
        let dir = ScratchDir::new();
        fs::write(dir.path().join("a.txt"), "old\n").unwrap();
        let mut made = Vec::new();
        let fence = Fence { walls: None };
        let outcome = apply_item(dir.path(), fence, &item, old_bytes, None, &mut made).map_err(|error| match error {
            // The create names the path as the item gave it.
            FilesError::Exists { path, folder: false } => format!("exists {}", path.display()),
            FilesError::Missing { path } => format!("missing {}", path.strip_prefix(dir.path()).unwrap().display()),
            other => format!("{other:?}"),
        });
        assert_eq!(outcome, expected.map_err(str::to_string), "{name}");
        let found: Vec<_> = FILES.iter().map(|path| fs::read_to_string(dir.path().join(path)).ok()).collect();
        assert_eq!(found, end.map(|text| text.map(str::to_string)), "{name}: files after");
        let root = fs::canonicalize(dir.path()).unwrap();
        let made: Vec<_> = made.iter().map(|folder| folder.strip_prefix(&root).unwrap().to_path_buf()).collect();
        assert_eq!(made, folder.into_iter().map(PathBuf::from).collect::<Vec<_>>(), "{name}: folders made");
    }
}
