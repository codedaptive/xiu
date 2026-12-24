use crate::support::{ccxiu, Item, Scratch, TingIndex};

const ORIGINAL: &[u8] = b"seed = 1\n\ndef score():\n    return 1\n\ntotal = score()\n";
const OLD: &str = "def score():\n    return 1";
const NEW: &str = "def score():\n    return 42";

#[test]
#[ignore]
fn gap_python_edit_symbol() {
    let item = Item::with_ting("A10", "Python edit changes only the named function");
    if !item.runs() {
        return;
    }
    let s = Scratch::new("python-a10");
    s.write("game.py", ORIGINAL);
    let s = TingIndex::init(s);
    let edit = ccxiu(&s, "edit").positional("game.py::score")
        .arg("old_source", OLD).arg("new_source", NEW).run();
    assert_eq!(edit.code, 0, "{}", edit.describe());
    assert_eq!(edit.outcome(), "written", "{}", edit.describe());
    assert_eq!(s.read("game.py"), b"seed = 1\n\ndef score():\n    return 42\n\ntotal = score()\n");
    assert_eq!(edit.new_hash(0), "9b48a1040f90144b55145f58b30eb84de7bdb33e6b999ce4e46f8ea9efa2e9c4");
}

#[test]
#[ignore]
fn gap_python_edit_parse_failure() {
    let item = Item::with_ting("A11", "Python edit reports the parser location without writing");
    if !item.runs() {
        return;
    }
    let s = Scratch::new("python-a11");
    s.write("game.py", ORIGINAL);
    let s = TingIndex::init(s);
    let edit = ccxiu(&s, "edit").positional("game.py::score")
        .arg("old_source", OLD).arg("new_source", "def score():\n    = 1").run();
    assert_eq!(edit.code, 1, "{}", edit.describe());
    assert_eq!(edit.outcome(), "refused", "{}", edit.describe());
    let answer = edit.answer();
    let reason = answer["reason"].as_str().unwrap();
    assert!(reason.starts_with("game.py would not parse: line 4, column 4 (column counted from 0 in UTF-16 units): "), "{reason}");
    assert_eq!(s.read("game.py"), ORIGINAL);
}

#[test]
#[ignore]
fn gap_python_edit_ambiguous() {
    let item = Item::with_ting("A12", "Python edit lists both matching function ids without writing");
    if !item.runs() {
        return;
    }
    let s = Scratch::new("python-a12");
    s.write("game.py", ORIGINAL);
    s.write("other.py", ORIGINAL);
    let s = TingIndex::init(s);
    let edit = ccxiu(&s, "edit").positional("score")
        .arg("old_source", OLD).arg("new_source", NEW).run();
    assert_eq!(edit.code, 1, "{}", edit.describe());
    assert_eq!(edit.outcome(), "refused", "{}", edit.describe());
    let answer = edit.answer();
    assert_eq!(answer["reason"], "score names 2 symbols, so nothing was changed.");
    let candidates = answer["candidates"].as_array().unwrap();
    assert_eq!(candidates.len(), 2, "{answer}");
    for (file, id) in [("game.py", "game.py::score"), ("other.py", "other.py::score")] {
        assert!(candidates.iter().any(|c| c["id"] == id && c["file"] == file && c["start_line"] == 3), "{answer}");
        assert_eq!(s.read(file), ORIGINAL);
    }
}
