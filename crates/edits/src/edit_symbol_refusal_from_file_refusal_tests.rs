// codechi:test zut
use crate::{EditSymbolRefusal, FileRefusal, Outcome, RefusalCause};

#[test]
fn file_refusal_becomes_an_answer_without_candidates() {
    let file = FileRefusal {
        cause: RefusalCause::FileMissing,
        outcome: Outcome::Stale,
        reason: "file changed".into(),
    };
    let EditSymbolRefusal::Answer { cause, outcome, reason, candidates } = EditSymbolRefusal::from(file) else {
        panic!("expected Answer");
    };
    assert_eq!(cause, RefusalCause::FileMissing);
    assert_eq!(outcome, Outcome::Stale);
    assert_eq!(reason, "file changed");
    assert!(candidates.is_empty());
}
