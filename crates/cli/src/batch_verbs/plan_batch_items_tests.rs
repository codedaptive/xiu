// codechi:test zut
use super::{plan_batch_items, CheckedItem, CheckedKind};
use crate::answer::Outcome;
use edits::{EditFileRequest, EditSymbolRequest};
use files::{BatchItem, Disk, MemoryDisk};
use std::path::{Path, PathBuf};
use ting::{FakeTing, SymbolAnswer};

#[test]
fn plan_batch_items_sibling_batch_rows() {
    let repo = Path::new("/repo");
    let hash = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    let link_hash = "73f6e4d39727b77e089fe9a31350672d5378265f828779eaa885a7dadcbc2b70";
    for (name, is_move, link, expected_hash, expected_outcome) in [
        ("move-file", true, false, None, None),
        ("delete-file", false, false, None, None),
        ("move-link", true, true, None, None),
        ("delete-link", false, true, None, None),
        ("move-missing", true, false, None, Some(Outcome::Refused)),
        ("delete-missing", false, false, None, Some(Outcome::Refused)),
        ("move-stale", true, false, Some("old"), Some(Outcome::Stale)),
        ("delete-stale", false, false, Some("old"), Some(Outcome::Stale)),
    ] {
        let disk = MemoryDisk::new();
        disk.create_dir(repo).unwrap();
        let target = repo.join("source");
        if !name.contains("missing") && !name.contains("stale") {
            if link { disk.symlink(Path::new("target"), &target).unwrap(); }
            else { disk.write_new(&target, b"abc").unwrap(); }
        }
        let expected = expected_hash.map(str::to_string);
        let kind = if is_move {
            CheckedKind::Move { destination: "dest".into(), expected_hash: expected.as_ref() }
        } else {
            CheckedKind::Delete { expected_hash: expected.as_ref() }
        };
        let item = CheckedItem { path: "source".into(), target, kind };
        let result = plan_batch_items(&disk, repo, None, &[], vec![item], &FakeTing::default());
        if let Some(outcome) = expected_outcome {
            assert_eq!(result.unwrap_err().outcome, outcome, "{name}");
            continue;
        }
        let planned = result.unwrap();
        let old_hash = Some(if link { link_hash } else { hash }.to_string());
        let item = if is_move {
            BatchItem::Move { path: PathBuf::from("source"), destination: PathBuf::from("dest"), old_hash: old_hash.clone() }
        } else {
            BatchItem::Delete { path: PathBuf::from("source"), old_hash: old_hash.clone() }
        };
        assert_eq!(planned.items, vec![item], "{name}");
        assert_eq!(planned.files.len(), if is_move { 2 } else { 1 }, "{name}");
        assert_eq!(planned.files[0].path, "source", "{name}");
        assert_eq!(planned.files[0].old_hash, old_hash, "{name}");
        assert_eq!(planned.files[0].new_hash, None, "{name}");
        assert_eq!(planned.files[0].old_chars, if link { 0 } else { 3 }, "{name}");
        if is_move {
            assert_eq!(planned.files[1].path, "dest", "{name}");
            assert_eq!(planned.files[1].old_hash, None, "{name}");
            assert_eq!(planned.files[1].new_hash, old_hash, "{name}");
            assert_eq!(planned.changed, vec!["source", "dest"], "{name}");
        } else {
            assert_eq!(planned.changed, vec!["source"], "{name}");
        }
    }
    for (name, path, existing, old, expected_reason) in [
        ("missing", "missing", false, "x", "item 0: missing does not exist; edit-file changes an existing file, use write to create one."),
        ("not-found", "source", true, "x", "item 0: old_string was not found in the file."),
        ("outside", "../outside", false, "x", "../outside: outside the repository root: ../outside"),
    ] {
        let disk = MemoryDisk::new();
        disk.create_dir(repo).unwrap();
        if existing { disk.write_new(&repo.join(path), b"abc").unwrap(); }
        let request = EditFileRequest { path: path.into(), old_string: old.into(), new_string: "z".into(), replace_all: false, base_hash: None, dry_run: false };
        let item = CheckedItem { path: path.into(), target: repo.join(path), kind: CheckedKind::EditFile(&request) };
        let answer = plan_batch_items(&disk, repo, None, &[], vec![item], &FakeTing::default()).unwrap_err();
        assert_eq!(answer.outcome, Outcome::Refused, "{name}");
        assert_eq!(answer.reason.as_deref(), Some(expected_reason), "{name}");
    }
    let disk = MemoryDisk::new();
    disk.create_dir(repo).unwrap();
    let request = EditSymbolRequest { symbol: "gone".into(), old_source: "old".into(), new_source: "new".into(), base_hash: None, dry_run: false };
    let mut ting = FakeTing::default();
    ting.symbols.insert("gone".into(), Ok(SymbolAnswer::NotFound { message: "not found".into() }));
    let item = CheckedItem { path: String::new(), target: PathBuf::new(), kind: CheckedKind::Edit(&request) };
    let answer = plan_batch_items(&disk, repo, None, &[], vec![item], &ting).unwrap_err();
    assert_eq!(answer.outcome, Outcome::Refused);
    assert_eq!(answer.reason.as_deref(), Some("item 0: not found"));
}
