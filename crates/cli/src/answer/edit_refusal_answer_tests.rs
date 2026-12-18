// codechi:test rit
use super::{edit_refusal_answer, Outcome, RefusalKind};
use crate::args::Verb;
use edits::{Candidate, EditSymbolRefusal};

#[test]
fn edit_refusal_answer_keeps_the_reason_and_ordered_candidates() {
    let source = edits::SymbolRefusal::OldSourceNotFound.to_string();
    let rows = [
        (
            EditSymbolRefusal::Answer {
                outcome: edits::Outcome::Refused, reason: source.clone(), candidates: vec![],
            },
            Outcome::Refused, Some(RefusalKind::OldSourceNotFound), source.as_str(), vec![],
        ),
        (
            EditSymbolRefusal::Answer {
                outcome: edits::Outcome::Refused,
                reason: "f matched 2 symbols".into(),
                candidates: vec![
                    Candidate { id: "b.rs::f".into(), file: "b.rs".into(), start_line: 8 },
                    Candidate { id: "a.rs::f".into(), file: "a.rs".into(), start_line: 2 },
                ],
            },
            Outcome::Refused, Some(RefusalKind::SymbolAmbiguous),
            "f matched 2 symbols",
            vec![("b.rs::f", "b.rs", 8), ("a.rs::f", "a.rs", 2)],
        ),
        (
            EditSymbolRefusal::Answer { outcome: edits::Outcome::Stale, reason: "hash changed".into(), candidates: vec![] },
            Outcome::Stale, None,
            "hash changed",
            vec![],
        ),
        (
            EditSymbolRefusal::Answer {
                outcome: edits::Outcome::Unavailable,
                reason: "no symbol answer".into(),
                candidates: vec![],
            },
            Outcome::Unavailable, None,
            "no symbol answer",
            vec![],
        ),
        (
            EditSymbolRefusal::Disk(files::FilesError::Missing { path: "src/a.rs".into() }),
            Outcome::Refused, Some(RefusalKind::PathMissing),
            "src/a.rs does not exist",
            vec![],
        ),
    ];
    for (refusal, outcome, kind, reason, candidates) in rows {
        let answer = edit_refusal_answer(Verb::Edit, refusal);
        assert_eq!(answer.kind, kind, "{reason}");
        assert_eq!(answer.outcome, outcome, "{reason}");
        assert_eq!(answer.reason.as_deref(), Some(reason), "{reason}");
        let places: Vec<_> = answer.candidates.iter().map(|c| (c.id.as_str(), c.file.as_str(), c.start_line)).collect();
        assert_eq!(places, candidates, "{reason}");
    }
}
