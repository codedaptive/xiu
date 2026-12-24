use crate::support::{ccxiu, Item, Run, Scratch, TingIndex};

fn written_crlf(run: Run, bytes: Vec<u8>, expected: &[u8]) {
    assert_eq!(run.code, 0, "{}", run.describe());
    assert_eq!(run.outcome(), "written", "{}", run.describe());
    assert_eq!(bytes, expected, "{}", run.describe());
    assert_eq!(run.files()[0]["eol"], "crlf", "{}", run.describe());
}

#[test]
#[ignore]
fn parity_crlf_rename_python() {
    let item = Item::with_ting("PARITY-crlf-rename-python", "rename keeps CRLF in the Python definition and caller");
    if !item.runs() {
        return;
    }
    let s = Scratch::new("crlf-rename-python");
    s.write("game.py", b"def score():\r\n    return 1\r\n\r\ndef caller():\r\n    return score()\r\n");
    let s = TingIndex::init(s);
    let run = ccxiu(&s, "rename").positional("score").positional("points").run();
    written_crlf(run, s.read("game.py"),
        b"def points():\r\n    return 1\r\n\r\ndef caller():\r\n    return points()\r\n");
}

fn delete_target(s: Scratch, path: &str, before: &[u8], after: &[u8]) {
    s.write(path, before);
    let s = TingIndex::init(s);
    let run = ccxiu(&s, "delete").positional("target").run();
    written_crlf(run, s.read(path), after);
}

#[test]
#[ignore]
fn parity_crlf_delete_typescript() {
    let item = Item::with_ting("PARITY-crlf-delete-typescript", "delete keeps CRLF on every remaining TypeScript line");
    if !item.runs() {
        return;
    }
    delete_target(
        Scratch::new("crlf-delete-ts"), "src/lib.ts",
        b"export function keepBefore(): number {\r\n    return 1;\r\n}\r\n\r\n\
          export function target(): number {\r\n    return 2;\r\n}\r\n\r\n\
          export function keepAfter(): number {\r\n    return 3;\r\n}\r\n",
        b"export function keepBefore(): number {\r\n    return 1;\r\n}\r\n\r\n\r\n\
          export function keepAfter(): number {\r\n    return 3;\r\n}\r\n",
    );
}

#[test]
#[ignore]
fn parity_crlf_delete_python() {
    let item = Item::with_ting("PARITY-crlf-delete-python", "delete keeps CRLF on every remaining Python line");
    if !item.runs() {
        return;
    }
    delete_target(
        Scratch::new("crlf-delete-python"), "game.py",
        b"seed = 1\r\n\r\ndef target():\r\n    return 2\r\n\r\ntotal = seed\r\n",
        b"seed = 1\r\n\r\n\r\ntotal = seed\r\n",
    );
}
