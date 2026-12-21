// codechi:test zut
use super::{resolve_symbol_place, FakeTing};
use crate::answer::RefusalKind;
use crate::{Outcome, Verb};
use std::path::Path;
use ting::{SymbolAnswer, TingError};

#[test]
fn a1_refusals() {
    let mut ting = FakeTing::default();
    for (result, outcome, kind, token) in [
        (Ok(SymbolAnswer::NotFound { message: "gone".into() }),
            Outcome::Refused, Some(RefusalKind::SymbolNotFound), "gone"),
        (Ok(SymbolAnswer::Stale { hash: "h1".into() }), Outcome::Stale, None, "hash h1"),
        (Err(TingError::OutsideRepo { index: "elsewhere".into() }),
            Outcome::Refused, Some(RefusalKind::OtherFolderIndex), "resolve Get"),
        (Err(TingError::NotAvailable), Outcome::Unavailable, None, "resolve Get"),
    ] {
        ting.symbols.insert("Get".into(), result);
        let answer = resolve_symbol_place(Verb::Delete, &ting, Path::new("."), "Get").unwrap_err();
        assert_eq!(answer.outcome, outcome);
        assert_eq!(answer.kind, kind, "{token}");
        assert!(answer.reason.unwrap().contains(token));
    }
}
