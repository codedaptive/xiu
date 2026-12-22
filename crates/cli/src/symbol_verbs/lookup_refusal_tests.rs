// codechi:test rit
use super::lookup_refusal;
use crate::answer::RefusalKind;
use crate::{Outcome, Verb};
use ting::{Completeness, Lookup, SymbolPlace, TingError};

#[test]
fn lookup_outcome_and_candidate_order() {
    let place = |start_line| SymbolPlace {
        id: "same".into(), name: "f".into(), kind: "function".into(), file: "a".into(),
        start_line, end_line: start_line, start_byte: 0, end_byte: 1, hash: "h".into(),
    };
    let completeness = Completeness { complete: false, reasons: vec![] };
    for (lookup, outcome, kind, token, lines) in [
        (Ok(Lookup::<()>::NotFound { message: "gone".into() }), Outcome::Refused, Some(RefusalKind::SymbolNotFound), "gone", vec![]),
        (Ok(Lookup::Ambiguous(vec![place(8), place(2)])), Outcome::Refused, Some(RefusalKind::SymbolAmbiguous), "f names 2", vec![8, 2]),
        (Ok(Lookup::NotCaughtUp { message: "busy".into(), completeness }), Outcome::Unavailable, None, "busy", vec![]),
        (Err(TingError::OutsideRepo { index: "away".into() }), Outcome::Refused, Some(RefusalKind::OtherFolderIndex), "away", vec![]),
        (Err(TingError::NotAvailable), Outcome::Unavailable, None, "", vec![]),
    ] {
        let answer = lookup_refusal(Verb::Rename, "f", lookup).unwrap_err();
        assert_eq!(answer.kind, kind, "{token}");
        assert_eq!(answer.outcome, outcome);
        assert!(answer.reason.unwrap().contains(token));
        assert_eq!(answer.candidates.iter().map(|c| c.start_line).collect::<Vec<_>>(), lines);
    }
}
