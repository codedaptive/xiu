// codechi:test zut
use crate::{Candidate, EditSymbolRefusal, Outcome, RefusalCause};

#[test]
fn caused_answer_keeps_cause_outcome_reason_and_candidates() {
    let places = vec![Candidate { id: "f".into(), file: "a.rs".into(), start_line: 3 }];
    let EditSymbolRefusal::Answer { cause, outcome, reason, candidates } =
        EditSymbolRefusal::caused(RefusalCause::SymbolAmbiguous, Outcome::Refused, "ambiguous", places)
    else {
        panic!("expected Answer");
    };
    assert_eq!(cause, RefusalCause::SymbolAmbiguous);
    assert_eq!(outcome, Outcome::Refused);
    assert_eq!(reason, "ambiguous");
    assert_eq!(candidates, [Candidate { id: "f".into(), file: "a.rs".into(), start_line: 3 }]);
}
