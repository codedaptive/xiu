// codechi:test zut
use super::{event_memory, MootContext};
use crate::{Answer, FileChange, Outcome, Recovered, RefusalKind, Verb};
use serde_json::Value;

#[test]
fn one_private_memory_only_for_events() {
    let context = MootContext { time: "now".into(), repository: "abc".into(), session: None };
    let mut answer = Answer {
        verb: Verb::EditFile,
        outcome: Outcome::Refused,
        files: ["secret/x.rs", "x.py", "README", "other.rs"].map(|path| FileChange {
            path: path.into(), old_hash: None, old_chars: 0, new_hash: None,
            lines_changed: edits::LinesChanged(None), eol: None,
        }).to_vec(),
        batch_id: None, reason: Some("private reason".into()), candidates: vec![], unverified: vec![],
        chain: vec![], removed: vec![], recovered: vec![], kept: vec![], next: String::new(),
        tokens_saved: 0, repeated: false, kind: Some(RefusalKind::OldTextNotFound), ting_told: true, parse_checked: true,
    };
    assert_eq!(event_memory(&answer, 1, &context).unwrap(), concat!(
        r#"{"format":1,"tool":"ccxiu","version":""#, env!("CARGO_PKG_VERSION"),
        r#"","time":"now","repository":"abc","verb":"edit-file","outcome":"refused","exit":1,"#,
        r#""kind":"old_text_not_found","languages":["py","rs"],"files":4,"recovered":0,"#,
        r#""ting_told":true,"parse_checked":true,"session":null}"#
    ));
    answer.kind = None;
    for (verb, outcome, exit, told, checked, expected) in [
        (Verb::Write, Outcome::Written, 0, true, true, None),
        (Verb::Write, Outcome::Stale, 4, true, true, Some("stale")),
        (Verb::Undo, Outcome::Written, 0, true, true, Some("written")),
        (Verb::Write, Outcome::Written, 0, false, true, Some("written")),
        (Verb::Write, Outcome::Written, 0, true, false, Some("written")),
        (Verb::Edit, Outcome::Unavailable, 3, true, true, Some("unavailable")),
        (Verb::Edit, Outcome::Failed, 5, true, true, Some("failed")),
    ] {
        answer.verb = verb;
        answer.outcome = outcome;
        answer.ting_told = told;
        answer.parse_checked = checked;
        let memory = event_memory(&answer, exit, &context).map(|s| serde_json::from_str::<Value>(&s).unwrap());
        assert_eq!(memory.is_some(), expected.is_some(), "{verb:?} {exit}");
        if let Some(row) = memory {
            assert_eq!(row["outcome"].as_str(), expected);
            assert_eq!(row.get("kind"), Some(&Value::Null));
            assert_eq!(row["ting_told"], told);
            assert_eq!(row["parse_checked"], checked);
        }
    }
    answer.outcome = Outcome::Written;
    answer.recovered.push(Recovered { batch_id: "private".into(), planned: false });
    assert!(event_memory(&answer, 0, &context).unwrap().contains(r#""recovered":1"#));
}
