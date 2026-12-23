// codechi:test zut
use super::inline_ting_answer;
use crate::answer::{Outcome, Unverified};
use ting::{CallSite, Completeness, CompletenessReason, FileHash, InlineCheckAnswer, InlineCheckLookup,
    InlineVerdict, Lookup, ReasonKind, TingError};

#[test]
fn inline_ting_answer_distinguishes_stale_unsupported_and_lookup_failures() {
    for (result, outcome, token) in [
        (Ok(InlineCheckLookup::Stale { hash: "disk".into() }), Outcome::Stale, "f.rs"),
        (Ok(InlineCheckLookup::Unsupported { id: None, reason: "lang".into() }), Outcome::Unavailable, "lang"),
        (Ok(InlineCheckLookup::Unsupported { id: Some("f".into()), reason: "type".into() }), Outcome::Refused, "type"),
        (Ok(InlineCheckLookup::Checked(Lookup::NotFound { message: "gone".into() })), Outcome::Refused, "gone"),
        (Err(TingError::NotAvailable), Outcome::Unavailable, "Ting"),
    ] {
        let error = inline_ting_answer("f", "f.rs", result, &mut vec![]).unwrap_err();
        assert_eq!(error.outcome, outcome, "{token}");
        assert!(error.reason.unwrap().contains(token), "{token}");
    }
}

#[test]
fn inline_ting_answer_checks_staleness_first_and_keeps_unverified_on_refusal() {
    let incomplete = |kinds: Vec<ReasonKind>| Some(Completeness {
        complete: false,
        reasons: kinds.into_iter().map(|kind| CompletenessReason { kind, detail: "detail".into() }).collect(),
    });
    for (stale, completeness, expected) in [
        (false, None, None),
        (false, Some(Completeness { complete: true, reasons: vec![] }), None),
        (false, incomplete(vec![ReasonKind::NameOnly]), None),
        (false, incomplete(vec![]), Some(Outcome::Refused)),
        (false, incomplete(vec![ReasonKind::NameOnly, ReasonKind::Dynamic]), Some(Outcome::Refused)),
        (true, incomplete(vec![ReasonKind::Dynamic]), Some(Outcome::Stale)),
    ] {
        let checked = InlineCheckLookup::Checked(Lookup::Answered(InlineCheckAnswer {
            id: "f".into(), completeness,
            verdict: InlineVerdict::Inlinable { body: "1".into(), params: vec![] },
            files: vec![FileHash { file: "caller.rs".into(), hash: Some("hash".into()), stale }],
            call_sites: vec![CallSite {
                file: "caller.rs".into(), line: 5, col: 1, end_col: 2, verified: false, side_effects: false, kind: None,
            }],
        }));
        let mut unverified = vec![];
        let result = inline_ting_answer("f", "f.rs", Ok(checked), &mut unverified);
        assert_eq!(unverified, vec![Unverified { file: "caller.rs".into(), line: 5, column: 1 }]);
        if stale {
            assert!(result.as_ref().unwrap_err().reason.as_ref().unwrap().contains("caller.rs"));
        }
        assert_eq!(result.err().map(|e| e.outcome), expected);
    }
}
