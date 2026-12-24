use crate::support::{ccxiu, Item, Run, Scratch, TingIndex};

const PATH: &str = "src/Badge.tsx";

fn fixture(name: &str) -> TingIndex {
    let s = Scratch::new(name);
    s.write(PATH, b"function count(): number { return 2; }\n\n\
        export function Badge() {\n    return <span>{count()}</span>;\n}\n\n\
        function keep(): number { return 3; }\n");
    TingIndex::init(s)
}

fn written(s: &Scratch, run: Run, expected: &[u8]) {
    assert_eq!(run.code, 0, "{}", run.describe());
    assert_eq!(run.outcome(), "written", "{}", run.describe());
    assert_eq!(s.read(PATH), expected, "{}", run.describe());
}

#[test]
#[ignore]
fn parity_tsx_edit() {
    let item = Item::with_ting("PARITY-tsx-edit", "edit changes only the TSX component and keeps its export");
    if !item.runs() {
        return;
    }
    let s = fixture("tsx-edit");
    let run = ccxiu(&s, "edit")
        .positional("src/Badge.tsx::Badge")
        .arg("old_source", "function Badge() {\n    return <span>{count()}</span>;\n}")
        .arg("new_source", "function Badge() {\n    return <strong>{count()}</strong>;\n}")
        .run();
    written(&s, run, b"function count(): number { return 2; }\n\n\
        export function Badge() {\n    return <strong>{count()}</strong>;\n}\n\n\
        function keep(): number { return 3; }\n");
}

#[test]
#[ignore]
fn parity_tsx_delete() {
    let item = Item::with_ting("PARITY-tsx-delete", "delete removes the TSX component including its export");
    if !item.runs() {
        return;
    }
    let s = fixture("tsx-delete");
    let run = ccxiu(&s, "delete").positional("Badge").run();
    written(&s, run, b"function count(): number { return 2; }\n\n\n\
        function keep(): number { return 3; }\n");
}

#[test]
#[ignore]
fn parity_tsx_rename() {
    let item = Item::with_ting("PARITY-tsx-rename", "rename updates the TSX definition and same-file JSX caller");
    if !item.runs() {
        return;
    }
    let s = fixture("tsx-rename");
    let run = ccxiu(&s, "rename").positional("count").positional("total").run();
    written(&s, run, b"function total(): number { return 2; }\n\n\
        export function Badge() {\n    return <span>{total()}</span>;\n}\n\n\
        function keep(): number { return 3; }\n");
}
