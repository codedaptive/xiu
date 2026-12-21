// codechi:test rit
use super::{answer_json, Answer, FileChange, Kept, Outcome, Recovered};
use crate::args::Verb;
use edits::{Candidate, LinesChanged};
use files::Eol;
use serde_json::json;

fn bare(verb: Verb, outcome: Outcome) -> Answer {
    Answer {
        verb,
        outcome,
        files: Vec::new(),
        batch_id: None,
        reason: None,
        candidates: Vec::new(),
        unverified: Vec::new(),
        chain: Vec::new(),
        removed: Vec::new(),
        recovered: Vec::new(),
        kept: Vec::new(),
        next: "n".to_string(),
        tokens_saved: 0,
        repeated: false,
        kind: None,
        ting_told: true,
        parse_checked: true,
    }
}

#[test]
fn answer_json_gives_the_spec_object_with_optional_keys_only_when_set() {
    let full = Answer {
        files: vec![
            FileChange {
                path: "a/x.rs".to_string(),
                old_hash: Some("h0".to_string()),
                old_chars: 30,
                new_hash: Some("h1".to_string()),
                lines_changed: LinesChanged(Some((12, 19))),
                eol: Some(Eol::Lf),
            },
            FileChange {
                path: "b.rs".to_string(),
                old_hash: None,
                old_chars: 0,
                new_hash: None,
                lines_changed: LinesChanged(None),
                eol: None,
            },
            FileChange {
                path: "c.txt".to_string(),
                old_hash: None,
                old_chars: 0,
                new_hash: Some("h2".to_string()),
                lines_changed: LinesChanged(Some((1, 1))),
                eol: Some(Eol::Crlf),
            },
        ],
        batch_id: Some("b1".to_string()),
        reason: Some("why".to_string()),
        candidates: vec![
            Candidate { id: "a.rs::f".into(), file: "a.rs".into(), start_line: 19 },
            Candidate { id: "a.rs::f".into(), file: "a.rs".into(), start_line: 3 },
        ],
        recovered: vec![
            Recovered { batch_id: "old".to_string(), planned: false },
            Recovered { batch_id: "older".to_string(), planned: true },
        ],
        kept: vec![Kept { batch_id: "far".to_string(), paths: vec!["other/y.rs".to_string(), "z.md".to_string()] }],
        tokens_saved: 42,
        repeated: false,
        kind: None,
        ting_told: true,
        parse_checked: true,
        ..bare(Verb::EditFile, Outcome::Written)
    };
    let rows = [
        (
            Answer {
                unverified: vec![super::Unverified { file: "a.rs".into(), line: 1, column: 0 }],
                chain: vec!["a".into(), "b".into()],
                removed: vec!["a".into()],
                ..bare(Verb::Rename, Outcome::Written)
            },
            json!({"verb":"rename","ok":true,"outcome":"written","files":[],"next":"n","tokens_saved":0,
                "unverified":[{"file":"a.rs","line":1,"column":0}],"chain":["a","b"],"removed":["a"]}),
        ),
        (
            bare(Verb::Rename, Outcome::Unavailable),
            json!({"verb": "rename", "ok": false, "outcome": "unavailable", "files": [], "next": "n", "tokens_saved": 0}),
        ),
        (
            bare(Verb::Delete, Outcome::Planned),
            json!({"verb": "delete", "ok": true, "outcome": "planned", "files": [], "next": "n", "tokens_saved": 0}),
        ),
        (
            full,
            json!({
                "verb": "edit-file", "ok": true, "outcome": "written",
                "files": [
                    {"path": "a/x.rs", "old_hash": "h0", "new_hash": "h1", "lines_changed": [12, 19], "eol": "lf"},
                    {"path": "b.rs", "lines_changed": []},
                    {"path": "c.txt", "new_hash": "h2", "lines_changed": [1, 1], "eol": "crlf"}
                ],
                "batch_id": "b1", "reason": "why",
                "candidates": [
                    {"id": "a.rs::f", "file": "a.rs", "start_line": 19},
                    {"id": "a.rs::f", "file": "a.rs", "start_line": 3}
                ],
                "recovered": [
                    {"batch_id": "old", "action": "undone"},
                    {"batch_id": "older", "action": "would be undone"}
                ],
                "kept": [{"batch_id": "far", "paths": ["other/y.rs", "z.md"]}],
                "next": "n", "tokens_saved": 42
            }),
        ),
    ];
    for (answer, expected) in rows {
        assert_eq!(answer_json(&answer), expected, "{answer:?}");
    }
}
