// codechi:test zit
use crate::completeness::Completeness;
use crate::file_hash::FileHash;
use crate::lookup::Lookup;
use crate::parse_lookup::parse_lookup;
use crate::reach_kind::ReachKind;
use crate::reachable_answer::ReachableAnswer;
use crate::reached_by::ReachedBy;

const H: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

fn by(id: Option<&str>, line: u32, kind: ReachKind) -> ReachedBy {
    ReachedBy { id: id.map(str::to_string), file: "src/lib.rs".to_string(), line, kind }
}

fn answer(reached: bool, by: Vec<ReachedBy>, from_outside: bool, stale: bool) -> ReachableAnswer {
    ReachableAnswer {
        id: "src/lib.rs::helper".to_string(),
        reached,
        by,
        from_outside,
        files: vec![FileHash { file: "src/lib.rs".to_string(), hash: Some(H.to_string()), stale }],
        completeness: Completeness { complete: true, reasons: vec![] },
    }
}

/// An answer text for `src/lib.rs::helper` with the given `reached`, `by` list, `from_outside` and file staleness.
fn text(reached: bool, by: &str, from_outside: bool, stale: bool) -> String {
    format!(r#"{{"id":"src/lib.rs::helper","reached":{reached},"by":[{by}],"from_outside":{from_outside},"files":[{{"file":"src/lib.rs","hash":"{H}","stale":{stale}}}],"completeness":{{"complete":true,"reasons":[]}},"indexState":[]}}"#)
}

#[test]
fn reachable_answer_rows() {
    let call = r#"{"id":"src/lib.rs::caller","file":"src/lib.rs","line":6,"kind":"call"}"#;
    let test = r#"{"id":"src/lib.rs::helper_works","file":"src/lib.rs","line":11,"kind":"test"}"#;
    let rows: [(&str, String, ReachableAnswer); 5] = [
        (
            "call and test",
            text(true, &format!("{call},{test}"), false, false),
            answer(
                true,
                vec![
                    by(Some("src/lib.rs::caller"), 6, ReachKind::Call),
                    by(Some("src/lib.rs::helper_works"), 11, ReachKind::Test),
                ],
                false,
                false,
            ),
        ),
        (
            "file-level reference has a null id",
            text(true, r#"{"id":null,"file":"src/lib.rs","line":1,"kind":"reference"}"#, false, false),
            answer(true, vec![by(None, 1, ReachKind::Reference)], false, false),
        ),
        ("not reached", text(false, "", false, false), answer(false, vec![], false, false)),
        ("from outside", text(true, call, true, false), answer(true, vec![by(Some("src/lib.rs::caller"), 6, ReachKind::Call)], true, false)),
        (
            "stale file keeps its entry",
            text(true, call, false, true),
            answer(true, vec![by(Some("src/lib.rs::caller"), 6, ReachKind::Call)], false, true),
        ),
    ];
    for (name, text, expected) in rows {
        assert_eq!(parse_lookup::<ReachableAnswer>(&text), Ok(Lookup::Answered(expected)), "row {name}");
    }
}
