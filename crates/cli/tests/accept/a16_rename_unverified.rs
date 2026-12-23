use crate::support::{ccxiu, parse, scratch_env, Item, Scratch, TingIndex};
use serde_json::Value;
use std::process::Command;

#[test]
#[ignore]
fn a16_rename_unverified_refactor_b() {
    let item = Item::with_ting("A16", "rename lists a name-only use without changing it");
    if !item.runs() {
        return;
    }
    let s = Scratch::new("a16");
    let definition = b"def Get():\n    return 1\n";
    let caller = b"def caller():\n    return Get()\n";
    s.write("sample.py", definition);
    s.write("other.py", caller);
    let s = TingIndex::init(s);

    let mut refs = Command::new("ccting");
    scratch_env(&mut refs, s.home());
    let refs = refs
        .args(["references", "--path"])
        .arg(s.repo())
        .args(["--json", "Get"])
        .output()
        .expect("run ccting references");
    assert!(refs.status.success(), "ccting references: {}", String::from_utf8_lossy(&refs.stderr));
    let refs = parse(String::from_utf8_lossy(&refs.stdout).trim()).expect("references JSON");
    let complete = refs.get("completeness").and_then(|value| value.get("complete"));
    let rename = ccxiu(&s, "rename").positional("Get").positional("Fetch").run();
    let answer = rename.answer();
    match complete {
        Some(Value::Bool(true)) => {}
        Some(Value::Bool(false)) => {
            let reasons = refs.get("completeness").and_then(|value| value.get("reasons"))
                .and_then(Value::as_array).unwrap_or_else(|| panic!("references missing reasons: {refs:?}"));
            assert!(!reasons.is_empty() && reasons.iter().all(|reason| {
                reason.get("kind").and_then(Value::as_str) == Some("name-only")
            }), "expected only name-only reasons: {refs:?}");
        }
        _ => panic!("references missing completeness: {refs:?}"),
    }
    assert_eq!(rename.code, 0, "{}", rename.describe());
    assert_eq!(s.read("sample.py"), b"def Fetch():\n    return 1\n");
    let places = answer.get("unverified").and_then(Value::as_array).expect("unverified array");
    assert_eq!(places.len(), 1, "{}", rename.describe());
    assert_eq!(places[0].get("file").and_then(Value::as_str), Some("other.py"));
    assert_eq!(places[0].get("line").and_then(Value::as_i64), Some(2));
    assert_eq!(places[0].get("column").and_then(Value::as_i64), Some(11));
    assert_eq!(s.read("other.py"), caller);
}
