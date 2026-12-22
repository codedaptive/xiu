use crate::support::{ccxiu, Item, Scratch, TingIndex};
use serde_json::Value;

#[test]
#[ignore]
fn a25_rename_walls_refactor_b() {
    let item = Item::with_ting("A25", "rename refuses a reference outside the zone walls before writing");
    if !item.runs() {
        return;
    }
    let s = Scratch::new("a25-rename");
    let definition = b"def Get():\n    return 1\n";
    let caller = b"from inside.sample import Get\n\ndef caller():\n    return Get() + 1\n";
    s.write("inside/sample.py", definition);
    s.write("uses.py", caller);
    let s = TingIndex::init(s);

    let rename = ccxiu(&s, "rename")
        .positional("Get")
        .positional("Fetch")
        .env("CODETEAM_ZONE_WALLS", "inside")
        .run();
    assert_eq!(rename.code, 1, "{}", rename.describe());
    assert_eq!(rename.answer().get("reason").and_then(Value::as_str),
        Some("uses.py: outside the zone walls: uses.py"), "{}", rename.describe());
    assert_eq!(s.read("inside/sample.py"), definition);
    assert_eq!(s.read("uses.py"), caller);
}
