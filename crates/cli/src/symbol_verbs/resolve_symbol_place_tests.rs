// codechi:test zut
use super::resolve_symbol_place;
use crate::answer::RefusalKind;
use crate::{Outcome, Verb};
use std::path::Path;
use ting::{FakeTing, SymbolAnswer, TingError};

#[test]
fn a1_refusals() {
    let mut ting = FakeTing::default();
    for (result, outcome, kind, token, next) in [
        (Ok(SymbolAnswer::NotFound { message: "gone".into() }),
            Outcome::Refused, Some(RefusalKind::SymbolNotFound), "gone", None),
        (Ok(SymbolAnswer::Stale { hash: "h1".into() }), Outcome::Stale, None, "hash h1", None),
        (Err(TingError::OutsideRepo { index: "elsewhere".into() }),
            Outcome::Refused, Some(RefusalKind::OtherFolderIndex), "resolve Get", None),
        (Err(TingError::NotAvailable), Outcome::Unavailable, None, "resolve Get", None),
        (Ok(SymbolAnswer::NotIndexed { id: "src/a.py::Get".into(), file: "src/a.py".into(), hash: "h1".into() }),
            Outcome::Unavailable, Some(RefusalKind::NotIndexed), "src/a.py is not in Ting's index",
            Some("change src/a.py with edit-file, which needs no symbol answer")),
    ] {
        ting.symbols.insert("Get".into(), result);
        let answer = resolve_symbol_place(Verb::Delete, &ting, Path::new("."), "Get").unwrap_err();
        assert_eq!(answer.outcome, outcome);
        assert_eq!(answer.kind, kind, "{token}");
        assert!(answer.reason.unwrap().contains(token));
        if let Some(next) = next {
            assert_eq!(answer.next, next);
        }
    }
}
