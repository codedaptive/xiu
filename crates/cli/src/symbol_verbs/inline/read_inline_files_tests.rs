// codechi:test zut
use super::read_inline_files;
use crate::answer::{Outcome, RefusalKind};
use crate::exit::exit_code_for;
use files::{Disk, Kept, KeptOp, KeptSide, MemoryDisk};
use serde_json::json;
use std::path::Path;

#[test]
fn read_inline_files_path_rows() {
    let hash = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    let place: ting::SymbolPlace = serde_json::from_value(json!({
        "id": "abc", "name": "abc", "kind": "function", "file": "b.rs",
        "start_line": 1, "end_line": 1, "start_byte": 0, "end_byte": 3, "hash": hash
    })).unwrap();
    let repo = Path::new("/repo");
    for (name, path, has_a, has_kept, kind, reason) in [
        ("place hash stale", "b.rs", false, false, None, None),
        ("existing folder", "a/../b.rs", true, false, None, None),
        ("kept root file", "a/../b.rs", true, true, Some(RefusalKind::KeptRecord), None),
        ("missing folder", "a/../b.rs", false, false, Some(RefusalKind::PathRefused), Some(r#"a/../b.rs: climbs out of its folder with "..""#)),
        ("outside root", "../x.rs", false, false, Some(RefusalKind::PathRefused), Some("../x.rs: outside the repository root: ../x.rs")),
    ] {
        let disk = MemoryDisk::new();
        disk.create_dir_all(repo).unwrap();
        if has_a {
            disk.create_dir_all(&repo.join("a")).unwrap();
        }
        disk.write_new(&repo.join("b.rs"), b"abc").unwrap();
        let answer = serde_json::from_value(json!({
            "id": "abc", "inlinable": true, "body": "1", "params": [],
            "call_sites": [{"file": path, "line": 1, "col": 0, "end_col": 3,
                            "verified": true, "side_effects": false}],
            "files": [{"file": path, "hash": hash, "stale": false}]
        })).unwrap();
        let kept = if has_kept {
            vec![Kept::with_sides(
                "batch",
                vec!["b.rs".into()],
                vec![KeptSide { path: "b.rs".into(), link: false, op: KeptOp::Write }],
            )]
        } else {
            vec![]
        };
        let mut row_place: ting::SymbolPlace = place.clone();
        if name == "place hash stale" {
            row_place.hash = files::hash_bytes(b"old");
        }
        let result = read_inline_files(&disk, repo, None, &kept, &row_place, &answer, false);
        if name == "place hash stale" {
            assert!(result.is_err(), "{name}: expected stale");
            let error = result.expect_err(name);
            assert_eq!(error.outcome, Outcome::Stale, "{name}");
            assert_eq!(error.reason.as_deref(), Some("b.rs: stale hash"), "{name}");
        } else if let Some(expected_kind) = kind {
            assert!(result.is_err(), "{name}: expected refusal");
            let error = result.expect_err(name);
            assert_eq!(error.outcome, Outcome::Refused, "{name}");
            assert_eq!(error.kind, Some(expected_kind), "{name}");
            assert_eq!(exit_code_for(error.outcome).number(), 1, "{name}");
            if let Some(expected) = reason {
                assert_eq!(error.reason.as_deref(), Some(expected), "{name}");
            }
        } else {
            assert_eq!(result.expect(name).0[0].content, b"abc", "{name}");
        }
    }
}
