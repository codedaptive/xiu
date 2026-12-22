// codechi:test zut
use super::{answer_text, Answer, FileChange, Kept, Outcome, Recovered};
use crate::args::Verb;
use edits::{Candidate, LinesChanged};
use files::Eol;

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
        next: "do this".to_string(),
        tokens_saved: 0,
        repeated: false,
        kind: None,
        ting_told: true,
        parse_checked: true,
    }
}

#[test]
fn answer_text_prints_each_part_on_its_line_with_next_last() {
    let full = Answer {
        files: vec![
            FileChange {
                path: "a/x.rs".to_string(),
                old_hash: Some("h0".to_string()),
                old_chars: 30,
                new_hash: Some("h1".to_string()),
                lines_changed: LinesChanged(Some((3, 3))),
                eol: Some(Eol::Lf),
            },
            FileChange {
                path: "b.rs".to_string(),
                old_hash: Some("h2".to_string()),
                old_chars: 12,
                new_hash: None,
                lines_changed: LinesChanged(None),
                eol: None,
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
        ..bare(Verb::Move, Outcome::Written)
    };
    let rows = [
        (
            Answer {
                unverified: vec![super::Unverified { file: "a.rs".into(), line: 1, column: 0 }],
                chain: vec!["a".into(), "b".into()],
                removed: vec!["a".into()],
                ..bare(Verb::Rename, Outcome::Written)
            },
            None,
            "rename: written\nunverified: a.rs:1:0\nchain: a\nchain: b\nremoved: a\nnext: do this\n",
        ),
        (bare(Verb::Edit, Outcome::Unavailable), None, "edit: unavailable\nnext: do this\n"),
        (bare(Verb::EditFile, Outcome::Planned), Some("[ccxiu] saved"), "edit-file: planned\n[ccxiu] saved\nnext: do this\n"),
        (
            full,
            Some("[ccxiu] saved"),
            "move: written\nfile a/x.rs h1\nfile b.rs\nbatch_id: b1\nreason: why\ncandidate: a.rs::f (a.rs:19)\n\
             candidate: a.rs::f (a.rs:3)\nrecovered: batch old undone\nrecovered: batch older would be undone\n\
             kept: batch far outside the walls: other/y.rs z.md\n[ccxiu] saved\nnext: do this\n",
        ),
    ];
    for (answer, line, expected) in rows {
        assert_eq!(answer_text(&answer, line), expected, "{answer:?}");
    }
}
