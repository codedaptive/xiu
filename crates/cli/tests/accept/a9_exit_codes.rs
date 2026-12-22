//! Acceptance item A9: one case for every exit code in SPEC-xiu-surface.md (docs/spec/ACCEPT-xiu.md, Step 1).

use crate::support::{ccxiu, parse, sha256_hex, Item, Run, Scratch};
use serde_json::Value;
use std::fs;
use std::path::Path;

const TEXT: &[u8] = b"alpha beta\n";
const LIB: &[u8] = b"fn f() {}\n";

/// One exit code's case: the code and outcome it must give, the file it must leave as it was, and the call.
struct Row<'a> {
    code: i32,
    outcome: Option<&'static str>,
    unchanged: Option<(&'static str, &'static [u8])>,
    run: Box<dyn Fn() -> Run + 'a>,
}

#[test]
#[ignore]
fn a9_exit_codes() {
    let _item = Item::new("A9", "every exit code shown by one case");
    let s = Scratch::new("a9-codes");
    for path in ["e0.txt", "e1.txt", "e4.txt", "ro/f.txt"] {
        s.write(path, TEXT);
    }
    s.write("lib.rs", LIB);
    let no_ting = s.empty_dir("no-ccting").to_string_lossy().into_owned();
    let edit_file = |path: &str, old: &str| {
        ccxiu(&s, "edit-file").positional(path).arg("old_string", old).arg("new_string", "gamma")
    };
    let rows = vec![
        Row { code: 0, outcome: Some("written"), unchanged: None, run: Box::new(|| edit_file("e0.txt", "beta").run()) },
        Row {
            code: 1,
            outcome: Some("refused"),
            unchanged: Some(("e1.txt", TEXT)),
            run: Box::new(|| edit_file("e1.txt", "not in the file").run()),
        },
        Row { code: 2, outcome: None, unchanged: None, run: Box::new(|| ccxiu(&s, "no-such-verb").run()) },
        Row {
            code: 3,
            outcome: Some("unavailable"),
            unchanged: Some(("lib.rs", LIB)),
            // PATH holds only an empty folder, so no ccting is reachable.
            run: Box::new(|| {
                ccxiu(&s, "edit")
                    .positional("lib.rs::f")
                    .arg("old_source", "fn f() {}")
                    .arg("new_source", "fn f() { }")
                    .env("PATH", &no_ting)
                    .run()
            }),
        },
        Row {
            code: 4,
            outcome: Some("stale"),
            unchanged: Some(("e4.txt", TEXT)),
            run: Box::new(|| edit_file("e4.txt", "beta").arg("base_hash", &sha256_hex(b"other")).run()),
        },
        Row {
            code: 5,
            outcome: None,
            unchanged: Some(("ro/f.txt", TEXT)),
            // A read-only folder blocks the temporary file on unix; a read-only file blocks the replace on
            // Windows. Run as root, the folder stays writable and this row cannot show 5.
            run: Box::new(|| {
                set_readonly(&s.path("ro/f.txt"), true);
                set_readonly(&s.path("ro"), true);
                let run = edit_file("ro/f.txt", "beta").run();
                set_readonly(&s.path("ro"), false);
                set_readonly(&s.path("ro/f.txt"), false);
                run
            }),
        },
    ];

    let mut failures = Vec::new();
    for row in &rows {
        let run = (row.run)();
        let mut wrong = Vec::new();
        if run.code != row.code {
            wrong.push(format!("exit {} (want {})", run.code, row.code));
        }
        if let Some(want) = row.outcome {
            let got = outcome_of(&run);
            if got.as_deref() != Some(want) {
                wrong.push(format!("outcome {got:?} (want {want})"));
            }
        }
        if let Some((path, bytes)) = row.unchanged {
            if s.read(path) != bytes {
                wrong.push(format!("{path} changed"));
            }
        }
        if !wrong.is_empty() {
            failures.push(format!("case exit {}: {}\n{}", row.code, wrong.join("; "), run.describe()));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
}

/// The answer's outcome, or None when stdout is not a JSON answer with an outcome: a row reports that instead of panicking, so
/// every row still runs.
fn outcome_of(run: &Run) -> Option<String> {
    parse(run.stdout.trim()).ok()?.get("outcome").and_then(Value::as_str).map(str::to_string)
}

fn set_readonly(path: &Path, readonly: bool) {
    let mut perms = fs::metadata(path).unwrap_or_else(|e| panic!("stat {}: {e}", path.display())).permissions();
    #[allow(clippy::permissions_set_readonly_false)]
    perms.set_readonly(readonly);
    fs::set_permissions(path, perms).unwrap_or_else(|e| panic!("chmod {}: {e}", path.display()));
}
