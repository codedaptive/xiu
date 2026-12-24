// codechi:test zut
use super::read_rename_files::read_rename_files;
use crate::answer::{Outcome, RefusalKind};
use crate::args::Verb;
use files::{Disk, MemoryDisk};
use refactor::{FilePlaces, Place};
use serde_json::json;
use std::path::Path;
use ting::PlaceKind;

#[test]
fn read_rename_files_rows() {
    let hash = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    let rows = [
        ("skip name-only use", "use", false, "a.rs", true, false, hash, 2, "skip"),
        ("refuse file", "use", true, "../outside", true, false, hash, 2, "path"),
        ("refuse place without file", "use", true, "../outside", false, false, hash, 2, "path"),
        ("missing read", "use", true, "a.rs", true, false, hash, 2, "stale"),
        ("hash mismatch", "use", true, "a.rs", true, true, "wrong", 2, "stale"),
        ("invalid span", "use", true, "a.rs", true, true, hash, 9, "span"),
        ("definition", "definition", true, "a.rs", true, true, hash, 2, "definition"),
        ("use", "use", true, "a.rs", true, true, hash, 2, "use"),
        ("import", "import", true, "a.rs", true, true, hash, 2, "import"),
        ("test name", "test-name", false, "a.rs", true, true, hash, 2, "test-name"),
    ];
    for (name, kind, verified, path, has_file, exists, file_hash, end_col, expected) in rows {
        let disk = MemoryDisk::new();
        let repo = Path::new("/repo");
        disk.create_dir_all(repo).unwrap();
        if exists {
            disk.write_new(&repo.join(path), b"abc").unwrap();
        }
        let answer = serde_json::from_value(json!({
            "id": "symbol", "completeness": {"complete": true},
            "places": [{"file": path, "line": 1, "col": 0, "end_col": end_col,
                        "kind": kind, "verified": verified}],
            "files": if has_file { vec![json!({"file": path, "hash": file_hash, "stale": false})] } else { vec![] },
        })).unwrap();
        let result = read_rename_files(&disk, repo, None, &[], Verb::Rename, &answer);
        match expected {
            "skip" => assert_eq!(result.unwrap(), (vec![], vec![]), "{name}"),
            "path" | "stale" | "span" => {
                let error = result.unwrap_err();
                match expected {
                    "path" => {
                        assert_eq!(error.outcome, Outcome::Refused, "{name}");
                        assert_eq!(error.kind, Some(RefusalKind::PathRefused), "{name}");
                    }
                    "stale" => {
                        assert_eq!(error.outcome, Outcome::Stale, "{name}");
                        assert_eq!(error.reason.as_deref(), Some("a.rs: stale hash"), "{name}");
                    }
                    _ => {
                        assert_eq!(error.outcome, Outcome::Refused, "{name}");
                        assert_eq!(error.reason.as_deref(), Some("a.rs:1: invalid reference span"), "{name}");
                    }
                }
            }
            _ => {
                let mapped = match expected {
                    "definition" => PlaceKind::Definition,
                    "use" => PlaceKind::Use,
                    "import" => PlaceKind::Import,
                    "test-name" => PlaceKind::TestName,
                    _ => unreachable!(),
                };
                assert_eq!(result.unwrap(), (
                    vec![FilePlaces { path: "a.rs".into(), language: "rust".into(), content: b"abc".to_vec(), places: vec![
                        Place { start_byte: 0, end_byte: 2, kind: mapped, verified }
                    ] }],
                    vec![(hash.into(), 3)],
                ), "{name}");
            }
        }
    }
}
