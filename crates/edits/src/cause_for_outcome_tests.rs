// codechi:test zut
use crate::cause_for_outcome::cause_for_outcome;
use crate::{Outcome, RefusalCause};

#[test]
fn cause_for_each_outcome() {
    for (outcome, expected) in [
        (Outcome::Stale, RefusalCause::StaleHash),
        (Outcome::Unavailable, RefusalCause::TingUnavailable),
        (Outcome::Refused, RefusalCause::PathRefused),
        (Outcome::Written, RefusalCause::PathRefused),
        (Outcome::Planned, RefusalCause::PathRefused),
    ] {
        assert_eq!(cause_for_outcome(outcome), expected, "{outcome:?}");
    }
}
