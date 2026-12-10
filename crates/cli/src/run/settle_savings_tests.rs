use super::settle_savings;
use crate::answer::{Answer, FileChange, Outcome};
use crate::args::Verb;
use edits::LinesChanged;
use std::path::Path;

#[test]
fn settle_savings_counts_nothing_without_a_session() {
    for json in [true, false] {
        let mut answer = Answer {
            verb: Verb::Rename,
            outcome: Outcome::Written,
            files: vec![FileChange {
                path: "lib.rs".to_string(),
                old_hash: Some("h0".to_string()),
                old_chars: 40,
                new_hash: Some("h1".to_string()),
                lines_changed: LinesChanged(Some((1, 1))),
                eol: None,
            }],
            batch_id: None,
            reason: None,
            candidates: Vec::new(),
            recovered: None,
            next: "n".to_string(),
            tokens_saved: 7,
        };
        let mut warnings = Vec::new();
        let line = settle_savings(
            &mut answer,
            json,
            Path::new("/no/such/repo"),
            &|_| None,
            0,
            &mut |warning| warnings.push(warning),
        );
        assert_eq!(line, None, "json {json}");
        assert_eq!(answer.tokens_saved, 0, "json {json}");
        assert!(warnings.is_empty(), "json {json}: {warnings:?}");
    }
}
