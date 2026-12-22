// codechi:test rit
use super::{file_answer, next_step, Answer, FileChange, Outcome};
use crate::args::Verb;
use edits::LinesChanged;
use files::Eol;

#[test]
fn file_answer_fills_the_answer_with_the_outcomes_next_step() {
    let file = FileChange {
        path: "a.txt".to_string(),
        old_hash: Some("h0".to_string()),
        old_chars: 10,
        new_hash: Some("h1".to_string()),
        lines_changed: LinesChanged(Some((2, 2))),
        eol: Some(Eol::Lf),
    };
    let rows = [
        (
            Verb::EditFile,
            Outcome::Written,
            vec![file.clone()],
            None,
        ),
        (
            Verb::Write,
            Outcome::Planned,
            vec![file.clone()],
            Some("the parse check was not run: no".to_string()),
        ),
        (
            Verb::EditFile,
            Outcome::Stale,
            Vec::new(),
            Some("stale".to_string()),
        ),
    ];
    for (verb, outcome, files, reason) in rows {
        let expected = Answer {
            verb,
            outcome,
            files: files.clone(),
            batch_id: None,
            reason: reason.clone(),
            candidates: Vec::new(),
            unverified: Vec::new(),
            chain: Vec::new(),
            removed: Vec::new(),
            recovered: Vec::new(),
            kept: Vec::new(),
            next: next_step(outcome).to_string(),
            tokens_saved: 0,
            repeated: false,
            kind: None,
            ting_told: true,
            parse_checked: true,
        };
        assert_eq!(file_answer(verb, outcome, files, reason), expected, "{verb:?} {outcome:?}");
    }
}
