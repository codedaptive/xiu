// codechi:test zut
use crate::{FileRefusal, Outcome, RefusalCause};

#[test]
fn caused_file_refusal_keeps_cause_outcome_and_reason() {
    let refusal = FileRefusal::caused(RefusalCause::FileExists, Outcome::Stale, "already there");
    assert_eq!(refusal.cause, RefusalCause::FileExists);
    assert_eq!(refusal.outcome, Outcome::Stale);
    assert_eq!(refusal.reason, "already there");
}
