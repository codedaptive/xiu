// codechi:test rit
use super::{resolve_symbol_place, FakeTing};
use crate::{Outcome, Verb};
use std::path::Path;
use ting::{SymbolAnswer, TingError};

#[test]
fn a1_refusals() {
    let mut ting = FakeTing::default();
    for (result, outcome, token) in [
        (Ok(SymbolAnswer::NotFound { message: "gone".into() }), Outcome::Refused, "gone"),
        (Ok(SymbolAnswer::Stale { hash: "h1".into() }), Outcome::Stale, "hash h1"),
        (Err(TingError::OutsideRepo { index: "elsewhere".into() }), Outcome::Refused, "resolve Get"),
        (Err(TingError::NotAvailable), Outcome::Unavailable, "resolve Get"),
    ] {
        ting.symbols.insert("Get".into(), result);
        let answer = resolve_symbol_place(Verb::Delete, &ting, Path::new("."), "Get").unwrap_err();
        assert_eq!(answer.outcome, outcome);
        assert!(answer.reason.unwrap().contains(token));
    }
}
