// codechi:test zut
use super::rewrite_refusal;
use crate::answer::{Outcome, RefusalKind};
use crate::args::Verb;
use refactor::{Place, PlanRefusal, Refusal};
use ting::PlaceKind;

#[test]
fn rewrite_refusal_names_the_failed_place() {
    let stop = PlanRefusal {
        path: "src/lib.rs".into(),
        refusal: Refusal {
            place: Place { start_byte: 40, end_byte: 43, kind: PlaceKind::Use, verified: true },
            line: 7,
            reason: "expected Get".into(),
        },
    };
    let answer = rewrite_refusal(Verb::Rename, &stop);
    assert_eq!(answer.outcome, Outcome::Refused);
    assert_eq!(answer.kind, Some(RefusalKind::RewriteRefused));
    assert_eq!(answer.reason.as_deref(), Some("src/lib.rs:7: expected Get"));
}
