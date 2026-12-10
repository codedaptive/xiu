//! Acceptance item A5: `--dry-run` writes nothing and returns the planned change (docs/spec/ACCEPT-xiu.md, Step 1).
//!
//! The rows are Step 1's verbs: edit-file, write, batch and undo, in the command-line form support/call.rs
//! describes.

use crate::support::{ccxiu, diff, parse, sha256_hex, snapshot, Call, Item, Scratch};
use std::collections::BTreeSet;

#[test]
#[ignore]
fn a5_dry_run() {
    let _item = Item::new("A5", "--dry-run writes nothing and returns the planned change");
    let s = Scratch::new("a5");
    s.write("a.txt", b"alpha\n");
    s.write("b.txt", b"beta\n");
    s.write("c.txt", b"gamma\n");
    s.write("d.txt", b"delta\n");

    // A real batch first, so the undo row has a finished batch to plan against.
    let real_items = format!(
        r#"[{{"op":"edit_file","path":"d.txt","old_string":"delta","new_string":"DELTA","base_hash":"{}"}}]"#,
        sha256_hex(b"delta\n")
    );
    let real = ccxiu(&s, "batch").arg("items", &real_items).run();
    assert_eq!(real.code, 0, "setup batch exit code\n{}", real.describe());
    let batch_id = real.batch_id();

    let before = snapshot(s.repo());
    let dry_items = format!(
        concat!(
            r#"[{{"op":"edit_file","path":"a.txt","old_string":"alpha","new_string":"ALPHA","base_hash":"{}"}},"#,
            r#"{{"op":"move_file","path":"b.txt","destination":"moved/b.txt","expected_hash":"{}"}},"#,
            r#"{{"op":"delete_file","path":"c.txt","expected_hash":"{}"}}]"#
        ),
        sha256_hex(b"alpha\n"),
        sha256_hex(b"beta\n"),
        sha256_hex(b"gamma\n")
    );
    let alpha_hash = sha256_hex(b"alpha\n");
    // (row, call, every path the real call would write). For the move, its source is enough: where the plan
    // names the destination is the binary's pick.
    let rows: Vec<(&str, Call, &[&str])> = vec![
        ("edit-file", ccxiu(&s, "edit-file").positional("a.txt")
            .arg("old_string", "alpha").arg("new_string", "ALPHA"), &["a.txt"]),
        ("write new", ccxiu(&s, "write").positional("new.txt").arg("content", "x\n").arg("base_hash", "absent"),
            &["new.txt"]),
        ("write existing", ccxiu(&s, "write").positional("a.txt").arg("content", "y\n").arg("base_hash", &alpha_hash),
            &["a.txt"]),
        ("batch", ccxiu(&s, "batch").arg("items", &dry_items), &["a.txt", "b.txt", "c.txt"]),
        ("undo", ccxiu(&s, "undo").positional(&batch_id), &["d.txt"]),
    ];

    let mut failures = Vec::new();
    for (name, call, paths) in rows {
        let run = call.flag("--dry-run").run();
        let changed = diff(&before, &snapshot(s.repo()));
        let mut wrong = Vec::new();
        if run.code != 0 {
            wrong.push(format!("exit code {}, expected 0", run.code));
        }
        // Read without panicking, so one row's bad answer is reported and the other rows still run.
        let answer = parse(run.stdout.trim()).ok();
        let outcome = answer.as_ref().and_then(|a| a.get("outcome")).and_then(|o| o.as_str()).map(str::to_string);
        if outcome.as_deref() != Some("planned") {
            wrong.push(format!("outcome {outcome:?}, expected planned"));
        }
        let planned: BTreeSet<&str> = answer
            .as_ref()
            .and_then(|a| a.get("files"))
            .and_then(|f| f.as_array())
            .into_iter()
            .flatten()
            .filter_map(|file| file.get("path").and_then(|p| p.as_str()))
            .collect();
        let missing: Vec<&str> = paths.iter().copied().filter(|path| !planned.contains(path)).collect();
        if !missing.is_empty() {
            wrong.push(format!("files[].path {planned:?} lacks {missing:?}"));
        }
        if !changed.is_empty() {
            wrong.push(format!("folder changed: {}", changed.join(", ")));
        }
        if !wrong.is_empty() {
            failures.push(format!("{name}: {}\n{}", wrong.join("; "), run.describe()));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
}
