use super::{file_answer, Answer, FileChange, Outcome};
use crate::args::Verb;
use edits::{Eol, LinesChanged};

#[test]
fn file_answer_fills_the_answer_with_the_outcomes_next_step() {
    let file = FileChange {
        path: "a.txt".to_string(),
        old_hash: Some("h0".to_string()),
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
            "pass new_hash as base_hash on your next change to this file",
        ),
        (
            Verb::Write,
            Outcome::Planned,
            vec![file.clone()],
            Some("the parse check was not run: no".to_string()),
            "run it again without --dry-run to write it",
        ),
        (
            Verb::EditFile,
            Outcome::Stale,
            Vec::new(),
            Some("stale".to_string()),
            "read the file again and pass its new hash as base_hash; nothing was written",
        ),
    ];
    for (verb, outcome, files, reason, next) in rows {
        let expected = Answer {
            verb,
            outcome,
            files: files.clone(),
            batch_id: None,
            reason: reason.clone(),
            candidates: Vec::new(),
            recovered: None,
            next: next.to_string(),
            tokens_saved: 0,
        };
        assert_eq!(file_answer(verb, outcome, files, reason), expected, "{verb:?} {outcome:?}");
    }
}
