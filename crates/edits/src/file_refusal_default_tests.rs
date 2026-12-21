// codechi:test zut
use crate::{FileRefusal, Outcome, RefusalCause};

#[test]
fn default_refusal_has_no_reason() {
    let refusal = FileRefusal::default();
    assert_eq!(refusal.cause, RefusalCause::PathRefused);
    assert_eq!(refusal.outcome, Outcome::Refused);
    assert_eq!(refusal.reason, "");
}
