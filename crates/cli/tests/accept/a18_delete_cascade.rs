use crate::support::{ccxiu, Item, Json, Scratch, TingIndex};

#[test]
#[ignore]
fn a18_delete_cascade_refactor_b() {
    let item = Item::with_ting("A18", "delete previews and removes three functions up to a shared callee");
    if !item.runs() {
        return;
    }
    let s = Scratch::new("a18");
    let original = b"def root():\n    return middle()\n\n\
        def middle():\n    return leaf()\n\n\
        def leaf():\n    return shared()\n\n\
        def shared():\n    return 1\n\n\
        def keep():\n    return shared()\n";
    s.write("chain.py", original);
    let s = TingIndex::init(s);

    let chain = Json::Arr(vec![
        Json::Str("chain.py::root".into()),
        Json::Str("chain.py::middle".into()),
        Json::Str("chain.py::leaf".into()),
    ]);
    let preview = ccxiu(&s, "delete").positional("root").arg("cascade", "preview").run();
    assert_eq!(preview.code, 0, "{}", preview.describe());
    assert_eq!(preview.answer().get("chain"), Some(&chain), "{}", preview.describe());
    assert_eq!(s.read("chain.py"), original);

    let apply = ccxiu(&s, "delete").positional("root").arg("cascade", "apply").run();
    assert_eq!(apply.code, 0, "{}", apply.describe());
    assert_eq!(apply.outcome(), "written", "{}", apply.describe());
    assert_eq!(apply.answer().get("removed"), Some(&chain), "{}", apply.describe());
    assert_eq!(apply.files().len(), 3, "{}", apply.describe());
    assert_eq!(s.read("chain.py"), b"\n\n\ndef shared():\n    return 1\n\ndef keep():\n    return shared()\n");
}
