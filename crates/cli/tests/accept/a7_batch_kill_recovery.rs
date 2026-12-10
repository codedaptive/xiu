//! Acceptance item A7: a killed `batch` is recovered from its record (docs/spec/ACCEPT-xiu.md, Step 1).
//!
//! The kill is `XIU_TEST_STOP_AFTER=2`: the files crate's batch writer is to read it and exit after its second file
//! write. That hook is the files lane's code; until it reads the variable, the preconditions below fail.

use crate::support::{ccxiu, item, sha256_hex, Scratch};
use std::fs;

#[test]
#[ignore]
fn a7_batch_kill_recovery() {
    let _item = item("A7", "batch killed after its second file is recovered by the next call");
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

    // Preconditions: the kill left a half state (k1 written, k3 not, one pending record), so the recovery check
    // below cannot pass on a batch that never started.
    assert_ne!(s.read("k1.txt"), b"kilo one\n", "k1.txt not written before the kill\n{}", killed.describe());
    assert_eq!(s.read("k3.txt"), b"kilo three\n", "k3.txt written despite the kill\n{}", killed.describe());
    let batches = s.path(".xiu/batches");
    let records: Vec<_> = fs::read_dir(&batches)
        .unwrap_or_else(|e| panic!("read {}: {e}\n{}", batches.display(), killed.describe()))
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
        .collect();
    assert_eq!(records.len(), 1, "want one pending record, got {records:?}\n{}", killed.describe());
    let pending = records[0].file_stem().map(|stem| stem.to_string_lossy().into_owned()).unwrap_or_default();

    // A real call, not --dry-run: recovery writes.
    let next = ccxiu(&s, "edit-file")
        .arg("path", "other.txt")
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
    if !next.output().contains(&pending) {
        wrong.push(format!("recovery of batch {pending} not reported"));
    }
    assert!(wrong.is_empty(), "{}\n{}", wrong.join("; "), next.describe());
}
