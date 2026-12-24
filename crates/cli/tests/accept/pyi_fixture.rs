use crate::support::{ccxiu, Item, Run, Scratch, TingIndex};

const STUB: &[u8] = b"def keep_before() -> int: ...\n\n\
    def target(x: int) -> int: ...\n\n\
    def keep_after() -> int: ...\n";
const INL: &[u8] = b"def bump(x: int) -> int:\n    return x + 1\n\n\
    def first(n: int) -> int:\n    return 2 * bump(n)\n";

fn rows(
    ids: [&'static str; 2],
    name: &str,
    files: &[(&str, &[u8])],
    next_checked: bool,
    invoke: impl Fn(&Scratch, &str) -> Run,
) {
    let id = format!("lib.pyi::{name}");
    let name_title = match name {
        "target" => "Ting has no symbol named target (.pyi not indexed)",
        "bump" => "Ting has no symbol named bump (.pyi not indexed)",
        _ => unreachable!(),
    };
    for (label, title, symbol, code, outcome, reason) in [
        (ids[0], name_title, name, 1, "refused",
            format!("No symbol named \"{name}\" in the index.")),
        (ids[1], "Ting does not index lib.pyi", id.as_str(), 3, "unavailable",
            "lib.pyi is not in Ting's index".to_string()),
    ] {
        let item = Item::with_ting(label, title);
        if !item.runs() {
            continue;
        }
        let s = Scratch::new(label);
        for &(path, bytes) in files {
            s.write(path, bytes);
        }
        let s = TingIndex::init(s);
        let run = invoke(&s, symbol);
        assert_eq!(run.code, code, "{}", run.describe());
        assert_eq!(run.outcome(), outcome, "{}", run.describe());
        let answer = run.answer();
        assert_eq!(answer["reason"], reason, "{}", run.describe());
        if symbol == id && next_checked {
            assert_eq!(answer["next"], "change lib.pyi with edit-file, which needs no symbol answer", "{}", run.describe());
        }
        assert_eq!(answer["files"], serde_json::json!([]), "{}", run.describe());
        for &(path, bytes) in files {
            assert_eq!(s.read(path), bytes, "{path}: {}", run.describe());
        }
    }
}

#[test]
#[ignore]
fn pyi_edit() {
    rows(["PYI-edit-name", "PYI-edit-id"], "target", &[("lib.pyi", STUB)], true, |s, symbol| {
        ccxiu(s, "edit").positional(symbol)
            .arg("old_source", "def target(x: int) -> int: ...")
            .arg("new_source", "def target(x: int) -> str: ...").run()
    });
}

#[test]
#[ignore]
fn pyi_rename() {
    rows(["PYI-rename-name", "PYI-rename-id"], "target", &[("lib.pyi", STUB)], true, |s, symbol| {
        ccxiu(s, "rename").positional(symbol).positional("renamed").run()
    });
}

#[test]
#[ignore]
fn pyi_delete() {
    rows(["PYI-delete-name", "PYI-delete-id"], "target", &[("lib.pyi", STUB)], true, |s, symbol| {
        ccxiu(s, "delete").positional(symbol).run()
    });
}

#[test]
#[ignore]
fn pyi_move() {
    rows(
        ["PYI-move-name", "PYI-move-id"], "target",
        &[("lib.pyi", STUB), ("dest.pyi", b"def other() -> int: ...\n")], true,
        |s, symbol| ccxiu(s, "move").positional(symbol).positional("dest.pyi").run(),
    );
}

#[test]
#[ignore]
fn pyi_inline() {
    rows(["PYI-inline-name", "PYI-inline-id"], "bump", &[("lib.pyi", INL)], true, |s, symbol| {
        ccxiu(s, "inline").positional(symbol).run()
    });
}
