use crate::support::{ccxiu, Item, Scratch, TingIndex};
use serde_json::Value;
use std::fs::File;
use std::time::{Duration, UNIX_EPOCH};

#[test]
#[ignore]
fn a15_rename_stale_refactor_b() {
    let item = Item::with_ting("A15", "rename writes nothing when a reference file has changed");
    if !item.runs() {
        return;
    }
    let s = Scratch::new("a15");
    let definition = b"def Get():\n    return 1\n";
    let changed = b"from inside.sample import Get\n\ndef caller():\n    return Get() + 2\n";
    s.write("inside/sample.py", definition);
    s.write("uses.py", b"from inside.sample import Get\n\ndef caller():\n    return Get() + 1\n");
    let before_index = UNIX_EPOCH + Duration::from_secs(1_577_836_800);
    for path in ["inside/sample.py", "uses.py"] {
        File::options().write(true).open(s.path(path)).unwrap().set_modified(before_index).unwrap();
    }
    let s = TingIndex::init(s);

    let file = File::options().write(true).open(s.path("uses.py")).unwrap();
    let indexed_time = file.metadata().unwrap().modified().unwrap();
    s.write("uses.py", changed);
    file.set_modified(indexed_time).unwrap();
    drop(file);
    let rename = ccxiu(&s, "rename").positional("Get").positional("Fetch").run();
    assert_eq!(rename.code, 4, "{}", rename.describe());
    assert_eq!(rename.outcome(), "stale", "{}", rename.describe());
    let answer = rename.answer();
    let reason = answer.get("reason").and_then(Value::as_str).expect("refusal reason");
    assert!(reason.contains("uses.py"), "{}", rename.describe());
    assert_eq!(s.read("inside/sample.py"), definition);
    assert_eq!(s.read("uses.py"), changed);
}
