//! Acceptance item A3: `edit-file` matches across line endings and keeps the file's own
//! (docs/spec/ACCEPT-xiu.md, Step 1).

use crate::support::{ccxiu, parse, Item, Scratch};

/// One case: the file's name and bytes, the edit's old and new text, the bytes and `eol` expected after.
struct Row {
    file: &'static str,
    before: &'static [u8],
    old_string: &'static str,
    new_string: &'static str,
    after: &'static [u8],
    eol: &'static str,
}

const ROWS: [Row; 2] = [
    Row {
        file: "crlf.txt",
        before: b"one\r\ntwo\r\nthree\r\n",
        old_string: "one\ntwo",
        new_string: "uno\ndos",
        after: b"uno\r\ndos\r\nthree\r\n",
        eol: "crlf",
    },
    Row {
        file: "lf.txt",
        before: b"one\ntwo\nthree\n",
        old_string: "one\r\ntwo",
        new_string: "uno\r\ndos",
        after: b"uno\ndos\nthree\n",
        eol: "lf",
    },
];

#[test]
#[ignore]
fn a3_line_endings() {
    let _item = Item::new("A3", "edit-file across line endings keeps the file's endings");
    let s = Scratch::new("a3");
    let failures: Vec<String> = ROWS.iter().filter_map(|row| check(&s, row)).collect();
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
}

fn check(s: &Scratch, row: &Row) -> Option<String> {
    s.write(row.file, row.before);
    let run = ccxiu(s, "edit-file")
        .positional(row.file)
        .arg("old_string", row.old_string)
        .arg("new_string", row.new_string)
        .run();
    if run.code != 0 {
        return Some(format!("{}: exit code {}, expected 0\n{}", row.file, run.code, run.describe()));
    }
    let bytes = s.read(row.file);
    if bytes != row.after {
        return Some(format!("{}: file is {:?}, expected {:?}\n{}", row.file, bytes, row.after, run.describe()));
    }
    // Read without panicking, so this row's bad answer is reported and the other row still runs.
    let answer = parse(run.stdout.trim()).ok();
    let files = answer.as_ref().and_then(|a| a.get("files")).and_then(|f| f.as_array());
    let eol = files.and_then(<[_]>::first).and_then(|f| f.get("eol")).and_then(|e| e.as_str()).map(str::to_string);
    if eol.as_deref() != Some(row.eol) {
        return Some(format!("{}: files[0].eol is {:?}, expected {}\n{}", row.file, eol, row.eol, run.describe()));
    }
    None
}
