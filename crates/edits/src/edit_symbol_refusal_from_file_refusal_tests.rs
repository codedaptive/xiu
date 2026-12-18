// codechi:test zut
use crate::{EditSymbolRefusal, FileRefusal, Outcome};

#[test]
fn file_refusal_becomes_an_answer_without_candidates() {
    let file = FileRefusal { outcome: Outcome::Stale, reason: "file changed".into() };
    let EditSymbolRefusal::Answer { outcome, reason, candidates } = EditSymbolRefusal::from(file) else {
        panic!("expected Answer");
    };
    assert_eq!(outcome, Outcome::Stale);
    assert_eq!(reason, "file changed");
    assert!(candidates.is_empty());
}
