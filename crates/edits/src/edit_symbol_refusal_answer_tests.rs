// codechi:test zut
use crate::{Candidate, EditSymbolRefusal, Outcome};

#[test]
fn answer_keeps_outcome_reason_and_candidates() {
    let places = vec![Candidate { id: "f".into(), file: "a.rs".into(), start_line: 3 }];
    let EditSymbolRefusal::Answer { outcome, reason, candidates } =
        EditSymbolRefusal::answer(Outcome::Refused, "ambiguous", places)
    else {
        panic!("expected Answer");
    };
    assert_eq!(outcome, Outcome::Refused);
    assert_eq!(reason, "ambiguous");
    assert_eq!(candidates, [Candidate { id: "f".into(), file: "a.rs".into(), start_line: 3 }]);
}
