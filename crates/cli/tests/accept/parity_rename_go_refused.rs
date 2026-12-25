use crate::support::{ccxiu, Item, Scratch, TingIndex};

#[test]
#[ignore]
fn parity_rename_go_refused() {
    let item = Item::with_ting(
        "PARITY-rename-go-refused",
        "rename refuses a Go cross-package rename Ting answers incompletely",
    );
    if !item.runs() {
        return;
    }
    let s = Scratch::new("rename-go-refused");
    let go_mod = b"module example.com/m\n\ngo 1.21\n";
    let a = b"package a\n\nfunc FetchUser() int {\n\treturn 1\n}\n";
    let b = b"package b\n\nimport \"example.com/m/a\"\n\nfunc Caller() int {\n\treturn a.FetchUser()\n}\n";
    s.write("go.mod", go_mod);
    s.write("a/a.go", a);
    s.write("b/b.go", b);
    let s = TingIndex::init(s);

    let run = ccxiu(&s, "rename").positional("FetchUser").positional("LoadUser").run();
    assert_eq!(run.code, 1, "{}", run.describe());
    assert_eq!(run.outcome(), "refused", "{}", run.describe());
    assert!(run.answer()["reason"].as_str().is_some_and(|reason| {
        reason.contains("incomplete") && reason.contains("not-indexed")
    }), "{}", run.describe());
    assert_eq!(s.read("go.mod"), go_mod, "{}", run.describe());
    assert_eq!(s.read("a/a.go"), a, "{}", run.describe());
    assert_eq!(s.read("b/b.go"), b, "{}", run.describe());
}
