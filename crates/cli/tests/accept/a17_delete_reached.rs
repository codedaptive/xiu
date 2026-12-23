use crate::support::{ccxiu, Item, Scratch, TingIndex};
use serde_json::Value;

#[test]
#[ignore]
fn a17_delete_reached_refactor_b() {
    let item = Item::with_ting("A17", "delete refuses a reached function and names the caller");
    if !item.runs() {
        return;
    }
    let s = Scratch::new("a17");
    let original = b"def target():\n    return 2\n\ndef caller():\n    return target()\n";
    s.write("sample.py", original);
    let s = TingIndex::init(s);

    let delete = ccxiu(&s, "delete").positional("target").run();
    assert_eq!(delete.code, 1, "{}", delete.describe());
    let answer = delete.answer();
    let reason = answer.get("reason").and_then(Value::as_str).expect("refusal reason");
    assert!(reason.contains("sample.py::caller"), "{}", delete.describe());
    assert_eq!(s.read("sample.py"), original);
}

#[test]
#[ignore]
fn a17_delete_test_callers_refactor_b() {
    let item = Item::with_ting("A17", "delete accepts only test callers with --allow-test-callers");
    if !item.runs() {
        return;
    }
    let s = Scratch::new("a17-tests");
    let original = b"def tested():\n    return 3\n\ndef test_value():\n    assert tested() == 3\n";
    s.write("test_only.py", original);
    let s = TingIndex::init(s);

    let refused = ccxiu(&s, "delete").positional("tested").run();
    assert_eq!(refused.code, 1, "{}", refused.describe());
    assert_eq!(s.read("test_only.py"), original);
    let allowed = ccxiu(&s, "delete").positional("tested").flag("--allow-test-callers").run();
    assert_eq!(allowed.code, 0, "{}", allowed.describe());
    assert_eq!(s.read("test_only.py"), b"\ndef test_value():\n    assert tested() == 3\n");
}
