use crate::support::{ccxiu, Item, Scratch, TingIndex};

#[test]
#[ignore]
fn a23_move_unsupported() {
    let item = Item::with_ting("A23", "move reports an unsupported Go source");
    if !item.runs() { return; }
    let s = Scratch::new("a23-move-go");
    let source = b"package sample\n\nfunc Get() int { return 1 }\n";
    s.write("source.go", source);
    let s = TingIndex::init(s);
    let result = ccxiu(&s, "move").positional("Get").positional("target.go").run();
    assert_eq!(result.code, 3, "{}", result.describe());
    assert!(result.stdout.contains("not supported for go yet"), "{}", result.describe());
    assert_eq!(s.read("source.go"), source);
    assert!(!s.exists("target.go"));
}
