// codechi:test zit
use super::support::Scratch;
use serde_json::{json, Value};
use std::fs;

const ID: &str = "a.py::f";
const OLD: &str = "def f():\n    pass";
const NEW: &str = "def f():\n    return 1";

struct Fixture {
    before: &'static str,
    start: usize,
    end: usize,
    edited: &'static str,
    renamed: &'static str,
    deleted: &'static str,
}

const LF: Fixture = Fixture {
    before: "x = 1\ndef f():\n    pass\ny = 2\n",
    start: 6,
    end: 23,
    edited: "x = 1\ndef f():\n    return 1\ny = 2\n",
    renamed: "x = 1\ndef fetch():\n    pass\ny = 2\n",
    deleted: "x = 1\ny = 2\n",
};

const CRLF: Fixture = Fixture {
    before: "x = 1\r\ndef f():\r\n    pass\r\ny = 2\r\n",
    start: 7,
    end: 25,
    edited: "x = 1\r\ndef f():\r\n    return 1\r\ny = 2\r\n",
    renamed: "x = 1\r\ndef fetch():\r\n    pass\r\ny = 2\r\n",
    deleted: "x = 1\r\ny = 2\r\n",
};

fn check(row: &Fixture, args: &[&str], expected: &str) {
    let s = Scratch::new();
    let path = s.repo.join("a.py");
    fs::write(&path, row.before).unwrap();
    let hash = files::hash_bytes(row.before.as_bytes());
    let mut command = s.command();
    s.fake_ting(&mut command, r#"{"parses":true}"#);
    command.env("TING_SYMBOL", json!({
        "id":ID, "name":"f", "kind":"function", "file":"a.py",
        "start_line":2, "end_line":3, "start_byte":row.start, "end_byte":row.end,
        "hash":hash, "source":&row.before[row.start..row.end]
    }).to_string());
    command.env("TING_REFERENCES", json!({
        "id":ID, "places":[{"file":"a.py", "line":2, "col":4, "end_col":5,
            "kind":"definition", "verified":true}],
        "files":[{"file":"a.py", "hash":hash, "stale":false}], "completeness":{"complete":true}
    }).to_string());
    command.env("TING_REACHABLE", json!({
        "id":ID, "reached":false, "by":[], "from_outside":false,
        "files":[], "completeness":{"complete":true}
    }).to_string());
    command.env("TING_ORPHANED_BY", json!({
        "ids":[ID], "orphaned":[], "files":[], "completeness":{"complete":true}
    }).to_string());
    let out = command.arg("--json").args(args).output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let answer: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(answer["outcome"], "written", "{answer}");
    assert_eq!(fs::read(path).unwrap(), expected.as_bytes());
}

macro_rules! ending_rows {
    ($row:ident, $edit:ident, $rename:ident, $delete:ident, $batch:ident) => {
        #[test]
        fn $edit() {
            check(&$row, &["edit", ID, "--old-source", OLD, "--new-source", NEW], $row.edited);
        }

        #[test]
        fn $rename() {
            check(&$row, &["rename", ID, "fetch"], $row.renamed);
        }

        #[test]
        fn $delete() {
            check(&$row, &["delete", ID], $row.deleted);
        }

        #[test]
        fn $batch() {
            let items = json!([{"op":"edit", "symbol":ID, "old_source":OLD, "new_source":NEW}]);
            check(&$row, &["batch", "--items", &items.to_string()], $row.edited);
        }
    };
}

ending_rows!(LF, edit_lf, rename_lf, delete_lf, batch_lf);
ending_rows!(CRLF, edit_crlf, rename_crlf, delete_crlf, batch_crlf);
