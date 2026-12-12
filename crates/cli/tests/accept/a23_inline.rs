use crate::support::{ccxiu, Item, Scratch, TingIndex};

#[test]
#[ignore]
fn a23_inline_unsupported() {
    let item = Item::with_ting("A23", "inline reports an unsupported Go source");
    if !item.runs() { return; }
    let s = Scratch::new("a23-inline-go");
    let source = b"package sample\n\nfunc Get() int { return 1 }\nfunc Caller() int { return Get() }\n";
    s.write("source.go", source);
    let s = TingIndex::init(s);
    let result = ccxiu(&s, "inline").positional("Get").run();
    assert_eq!(result.code, 3, "{}", result.describe());
    assert!(result.stdout.contains("not supported for go yet"), "{}", result.describe());
    assert_eq!(s.read("source.go"), source);
}
