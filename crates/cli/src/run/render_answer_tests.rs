// codechi:test zut
use super::render_answer;
use crate::answer::{Answer, Outcome};
use crate::args::Verb;
use serde_json::json;

fn unavailable() -> Answer {
    Answer {
        verb: Verb::Move,
        outcome: Outcome::Unavailable,
        files: Vec::new(),
        batch_id: None,
        reason: Some("why".to_string()),
        candidates: Vec::new(),
        unverified: Vec::new(),
        chain: Vec::new(),
        removed: Vec::new(),
        recovered: Vec::new(),
        kept: Vec::new(),
        next: "retry".to_string(),
        tokens_saved: 0,
        repeated: false,
        kind: None,
        ting_told: true,
        parse_checked: true,
    }
}

#[test]
fn render_answer_prints_one_json_line_or_the_text() {
    let json_out = render_answer(&unavailable(), true, Some("[ccxiu] saved"));
    assert!(json_out.ends_with('\n') && json_out.lines().count() == 1, "{json_out}");
    let value: serde_json::Value = serde_json::from_str(&json_out).unwrap();
    assert_eq!(
        value,
        json!({"verb": "move", "ok": false, "outcome": "unavailable", "files": [], "reason": "why",
               "next": "retry", "tokens_saved": 0})
    );
    let rows = [
        (None, "move: unavailable\nreason: why\nnext: retry\n"),
        (Some("[ccxiu] saved"), "move: unavailable\nreason: why\n[ccxiu] saved\nnext: retry\n"),
    ];
    for (line, expected) in rows {
        assert_eq!(render_answer(&unavailable(), false, line), expected, "{line:?}");
    }
}
