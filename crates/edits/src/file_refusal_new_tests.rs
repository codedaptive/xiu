// codechi:test zut
use crate::{FileRefusal, Outcome, RefusalCause};

#[test]
fn new_file_refusal_keeps_outcome_and_reason() {
    let refusal = FileRefusal::new(Outcome::Stale, "hash changed");
    assert_eq!(refusal.cause, RefusalCause::StaleHash);
    assert_eq!(refusal.outcome, Outcome::Stale);
    assert_eq!(refusal.reason, "hash changed");
}
