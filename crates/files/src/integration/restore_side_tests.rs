// codechi:test zit
//! restore_side: old bytes written back (folders made as needed), or the file deleted when it was absent before.

use crate::record::{restore_side, Side};
use crate::walls::Fence;
use super::scratch_dir_tests::ScratchDir;
use std::fs;
use std::path::PathBuf;

/// (name, side path, old bytes, the target's bytes after the restore)
type Case = (&'static str, &'static str, Option<&'static [u8]>, Option<&'static [u8]>);

#[test]
fn restore_side_cases() {
    let cases: [Case; 3] = [
        ("write back over a file", "a.txt", Some(b"old\n"), Some(b"old\n")),
        ("write back into a gone folder", "gone/a.txt", Some(b"old\n"), Some(b"old\n")),
        ("delete", "a.txt", None, None),
    ];
    for (name, path, old_bytes, expected) in cases {
        let dir = ScratchDir::new();
        fs::write(dir.path().join("a.txt"), b"new\n").unwrap();
        let side = Side { path: PathBuf::from(path), old_hash: None, new_hash: None, old_bytes: old_bytes.map(<[u8]>::to_vec), link: None, link_hashed: false };
        let outcome = restore_side(dir.path(), Fence { walls: None }, &side)
            .map(|()| fs::read(dir.path().join(path)).ok())
            .map_err(|error| format!("{error:?}"));
        assert_eq!(outcome, Ok(expected.map(<[u8]>::to_vec)), "{name}");
    }
}
