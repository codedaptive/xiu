use crate::{Answer, Eol, FileEntry, LinesChanged, Outcome};
use serde_json::json;

#[test]
fn answer_serialises_to_spec_shape() {
    let written = Answer {
        verb: "write".to_string(),
        ok: true,
        outcome: Outcome::Written,
        files: vec![FileEntry {
            path: "a.txt".to_string(),
            old_hash: None,
            new_hash: Some("cc33".to_string()),
            lines_changed: LinesChanged(Some((1, 2))),
            eol: Eol::Lf,
        }],
        batch_id: Some("b1".to_string()),
        reason: None,
        candidates: None,
        next: "n".to_string(),
        tokens_saved: 7,
    };
    let refused = Answer {
        verb: "edit-file".to_string(),
        ok: false,
        outcome: Outcome::Refused,
        files: vec![],
        batch_id: None,
        reason: Some("r".to_string()),
        candidates: Some(vec!["c1".to_string()]),
        next: "n".to_string(),
        tokens_saved: 0,
    };
    let rows = [
        (
            written,
            json!({"verb": "write", "ok": true, "outcome": "written",
                   "files": [{"path": "a.txt", "old_hash": null,
                              "new_hash": "cc33", "lines_changed": [1, 2], "eol": "lf"}],
                   "batch_id": "b1", "reason": null, "candidates": null, "next": "n", "tokens_saved": 7}),
        ),
        (
            refused,
            json!({"verb": "edit-file", "ok": false, "outcome": "refused", "files": [],
                   "batch_id": null, "reason": "r", "candidates": ["c1"], "next": "n", "tokens_saved": 0}),
        ),
    ];
    for (answer, want) in rows {
        assert_eq!(serde_json::to_value(&answer).unwrap(), want, "{answer:?}");
    }
}
