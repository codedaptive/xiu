// codechi:test zut
use crate::pass_guard::pass_guard;
use crate::{FileRefusal, GuardDecision, Outcome};

#[test]
fn passes_or_returns_the_guard_outcome_and_reason() {
    for (name, decision, want) in [
        ("proceed", GuardDecision::Proceed, Ok(())),
        ("stale", GuardDecision::Stale { reason: "changed".into() },
         Err(FileRefusal { outcome: Outcome::Stale, reason: "changed".into() })),
        ("refused", GuardDecision::Refused { reason: "exists".into() },
         Err(FileRefusal { outcome: Outcome::Refused, reason: "exists".into() })),
    ] {
        assert_eq!(pass_guard(decision), want, "{name}");
    }
}
