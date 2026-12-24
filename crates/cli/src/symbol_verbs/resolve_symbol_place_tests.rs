// codechi:test zut
use super::resolve_symbol_place;
use crate::answer::RefusalKind;
use crate::{Outcome, Verb};
use edits::Candidate;
use std::path::Path;
use ting::{FakeTing, SymbolAnswer, SymbolPlace, TingError};

#[test]
fn a1_refusals() {
    let mut ting = FakeTing::default();
    let place = |file: &str, start_line| SymbolPlace {
        id: format!("{file}::Get"), name: "Get".into(), kind: "function".into(), file: file.into(),
        start_line, end_line: start_line, start_byte: 0, end_byte: 1, hash: "h1".into(),
    };
    for (symbol, result, outcome, kind, token, next, candidates) in [
        ("Get", Ok(SymbolAnswer::NotFound { message: "gone".into() }),
            Outcome::Refused, Some(RefusalKind::SymbolNotFound), "gone",
            "fix what the reason names and run it again; nothing was written", vec![]),
        ("Get", Ok(SymbolAnswer::Ambiguous(vec![place("src/a.py", 3), place("src/b.py", 9)])),
            Outcome::Refused, Some(RefusalKind::SymbolAmbiguous), "Get names 2 symbols, so nothing was changed.",
            "fix what the reason names and run it again; nothing was written",
            vec![
                Candidate { id: "src/a.py::Get".into(), file: "src/a.py".into(), start_line: 3 },
                Candidate { id: "src/b.py::Get".into(), file: "src/b.py".into(), start_line: 9 },
            ]),
        ("Get", Ok(SymbolAnswer::Stale { hash: "h1".into() }),
            Outcome::Stale, Some(RefusalKind::IndexBehind), "hash h1",
            "read the file again and pass its new hash as base_hash; nothing was written", vec![]),
        ("Get", Err(TingError::OutsideRepo { index: "elsewhere".into() }),
            Outcome::Refused, Some(RefusalKind::OtherFolderIndex), "resolve Get",
            "fix what the reason names and run it again; nothing was written", vec![]),
        ("Get", Err(TingError::NotAvailable),
            Outcome::Unavailable, Some(RefusalKind::TingUnavailable), "resolve Get",
            "install or update ccting so it answers what this command needs, then run it again; nothing was written",
            vec![]),
        ("src/a.py::Get",
            Ok(SymbolAnswer::NotIndexed { id: "src/a.py::Get".into(), file: "src/a.py".into(), hash: "h1".into() }),
            Outcome::Unavailable, Some(RefusalKind::NotIndexed), "src/a.py is not in Ting's index",
            "change src/a.py with edit-file, which needs no symbol answer", vec![]),
    ] {
        ting.symbols.insert(symbol.into(), result);
        let answer = resolve_symbol_place(Verb::Delete, &ting, Path::new("."), symbol).unwrap_err();
        assert_eq!(answer.outcome, outcome, "{token}");
        assert_eq!(answer.kind, kind, "{token}");
        assert_eq!(answer.candidates, candidates, "{token}");
        assert_eq!(answer.next, next, "{token}");
        assert!(answer.reason.unwrap().contains(token), "{token}");
    }
}
