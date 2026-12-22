// codechi:test rit
use super::incomplete_reason;
use ting::{Completeness, CompletenessReason, ReasonKind};

#[test]
fn reasons_keep_kind_and_detail_in_order() {
    let mut answer = Completeness { complete: true, reasons: vec![] };
    assert_eq!(incomplete_reason(&answer), None);
    answer.complete = false;
    assert!(incomplete_reason(&answer).unwrap().ends_with("so nothing was changed."));
    for (kind, detail) in [
        (ReasonKind::NotIndexed, "a"), (ReasonKind::Unresolved, "b"),
        (ReasonKind::NameOnly, "c"), (ReasonKind::Dynamic, "d"),
        (ReasonKind::Stale, "e"), (ReasonKind::Other("unknown".into()), "f"),
    ] {
        answer.reasons.push(CompletenessReason { kind, detail: detail.into() });
    }
    let reason = incomplete_reason(&answer).unwrap();
    assert!(reason.contains("not-indexed: a; unresolved: b; name-only: c; dynamic: d; stale: e; unknown: f"));
}
