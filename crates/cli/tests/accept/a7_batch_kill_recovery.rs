//! Acceptance item A7: a killed `batch` is recovered from its record (docs/spec/ACCEPT-xiu.md, Step 1).
//!
//! The kill is `XIU_TEST_STOP_AFTER=2`: the files crate's batch writer reads it and exits after its second file
//! write, leaving the batch's record pending. The next call must undo that batch and report it.

use crate::support::{ccxiu, parse, sha256_hex, Item, Scratch};
use std::fs;
use std::path::{Path, PathBuf};

#[test]
#[ignore]
fn a7_batch_kill_recovery() {
    let _item = Item::new("A7", "batch killed after its second file is recovered by the next call");
    let s = Scratch::new("a7");
    let files = [("k1.txt", "kilo one\n"), ("k2.txt", "kilo two\n"), ("k3.txt", "kilo three\n")];
    for (path, text) in files {
        s.write(path, text.as_bytes());
    }
    s.write("other.txt", b"other text\n");
    let items: Vec<String> = files
        .iter()
        .map(|(path, text)| {
            let hash = sha256_hex(text.as_bytes());
            format!(r#"{{"op":"edit_file","path":"{path}","old_string":"kilo","new_string":"KILO","base_hash":"{hash}"}}"#)
        })
        .collect();
    let killed = ccxiu(&s, "batch")
        .arg("items", &format!("[{}]", items.join(",")))
        .env("XIU_TEST_STOP_AFTER", "2")
        .run();

    // Preconditions: the kill left a half state (k1 and k2 written, k3 not, one pending record), so the recovery
    // check below cannot pass on a batch that never started.
    assert_ne!(s.read("k1.txt"), b"kilo one\n", "k1.txt not written before the kill\n{}", killed.describe());
    assert_ne!(s.read("k2.txt"), b"kilo two\n", "k2.txt not written before the kill\n{}", killed.describe());
    assert_eq!(s.read("k3.txt"), b"kilo three\n", "k3.txt written despite the kill\n{}", killed.describe());
    let batches = s.path(".xiu/batches");
    assert!(batches.is_dir(), "no {} after the kill\n{}", batches.display(), killed.describe());
    let records = batch_records(&batches);
    assert_eq!(records.len(), 1, "want one pending record, got {records:?}\n{}", killed.describe());
    let pending = records[0].file_stem().map(|stem| stem.to_string_lossy().into_owned()).unwrap_or_default();

    // A real call, not --dry-run: recovery writes.
    let next = ccxiu(&s, "edit-file")
        .positional("other.txt")
        .arg("old_string", "other")
        .arg("new_string", "OTHER")
        .run();

    let mut wrong = Vec::new();
    if next.code == -1 {
        wrong.push("the next call was ended by a signal".to_string());
    }
    for (path, text) in files {
        if s.read(path) != text.as_bytes() {
            wrong.push(format!("{path} not restored"));
        }
    }
    // The next call's answer lists the recovery as `recovered: [{batch_id, action}]`: one entry, the pending batch,
    // with the action "undone".
    let answer = parse(next.stdout.trim()).ok();
    let entries = answer.as_ref().and_then(|a| a.get("recovered")).and_then(|r| r.as_array()).unwrap_or_default();
    let field = |key: &str| entries.first().and_then(|e| e.get(key)).and_then(|v| v.as_str()).map(str::to_string);
    if entries.len() != 1 {
        wrong.push(format!("recovered has {} entries (want 1): {entries:?}", entries.len()));
    }
    if field("batch_id").as_deref() != Some(pending.as_str()) {
        wrong.push(format!("recovered[0].batch_id {:?} (want {pending})", field("batch_id")));
    }
    if field("action").as_deref() != Some("undone") {
        wrong.push(format!("recovered[0].action {:?} (want undone)", field("action")));
    }
    // The record is deleted once recovered; a missing folder counts as no record.
    let left = if batches.is_dir() { batch_records(&batches) } else { Vec::new() };
    if !left.is_empty() {
        wrong.push(format!("records left after recovery: {left:?}"));
    }
    assert!(wrong.is_empty(), "{}\n{}", wrong.join("; "), next.describe());
}

/// The `*.json` batch records in `batches`.
fn batch_records(batches: &Path) -> Vec<PathBuf> {
    fs::read_dir(batches)
        .unwrap_or_else(|e| panic!("read {}: {e}", batches.display()))
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
        .collect()
}
