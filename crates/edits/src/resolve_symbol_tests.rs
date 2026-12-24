// codechi:test zut
use crate::resolve_symbol::resolve_symbol;
use crate::{Candidate, EditSymbolRefusal, Outcome, RefusalCause};
use std::path::Path;
use ting::{FakeTing, FoundSymbol, SymbolAnswer, SymbolPlace, TingError};

fn place(start_line: u32) -> SymbolPlace {
    SymbolPlace {
        id: "src/a.rs::dup".into(),
        name: "dup".into(),
        kind: "function".into(),
        file: "src/a.rs".into(),
        start_line,
        end_line: start_line + 1,
        start_byte: 0,
        end_byte: 4,
        hash: "abc".into(),
    }
}

fn candidate(start_line: u32) -> Candidate {
    Candidate { id: "src/a.rs::dup".into(), file: "src/a.rs".into(), start_line }
}

type Want = Result<FoundSymbol, (RefusalCause, Outcome, &'static str, Vec<Candidate>)>;

#[test]
fn resolve_symbol_maps_each_ting_answer() {
    let found = FoundSymbol { place: place(3), source: "fn dup() {}".into() };
    let failed = TingError::Failed { code: Some(1), stderr: "no index\n".into() };
    let rows: Vec<(&str, Result<SymbolAnswer, TingError>, Want)> = vec![
        ("found", Ok(SymbolAnswer::Found(found.clone())), Ok(found)),
        ("ambiguous, one id twice", Ok(SymbolAnswer::Ambiguous(vec![place(3), place(9)])), Err((
            RefusalCause::SymbolAmbiguous,
            Outcome::Refused,
            "dup names 2 symbols, so nothing was changed.",
            vec![candidate(3), candidate(9)],
        ))),
        ("not found", Ok(SymbolAnswer::NotFound { message: "no symbol named dup".into() }),
         Err((RefusalCause::SymbolNotFound, Outcome::Refused, "no symbol named dup", vec![]))),
        ("stale", Ok(SymbolAnswer::Stale { hash: "abc".into() }), Err((
            RefusalCause::IndexBehind,
            Outcome::Stale,
            "Code Chi Ting's index is behind the file that holds dup: the file on disk has hash abc.",
            vec![],
        ))),
        ("not indexed", Ok(SymbolAnswer::NotIndexed { id: "src/a.rs::dup".into(), file: "src/a.rs".into(), hash: "abc".into() }),
         Err((RefusalCause::NotIndexed, Outcome::Unavailable, "src/a.rs is not in Ting's index", vec![]))),
        ("outside repo", Err(TingError::OutsideRepo { index: "/up".into() }), Err((
            RefusalCause::OtherFolderIndex,
            Outcome::Refused,
            "Code Chi Ting could not resolve dup: ccting answered from the index at /up, not this repository's; refused.",
            vec![],
        ))),
        ("not available", Err(TingError::NotAvailable),
         Err((RefusalCause::TingUnavailable, Outcome::Unavailable, "Code Chi Ting could not resolve dup: Code Chi Ting is not available.", vec![]))),
        ("failed", Err(failed),
         Err((RefusalCause::TingUnavailable, Outcome::Unavailable, "Code Chi Ting could not resolve dup: ccting failed (exit 1): no index.", vec![]))),
        ("unreadable", Err(TingError::Unreadable { detail: "not json".into() }), Err((
            RefusalCause::TingUnavailable,
            Outcome::Unavailable,
            "Code Chi Ting could not resolve dup: ccting's answer could not be read: not json.",
            vec![],
        ))),
    ];
    for (name, answer, want) in rows {
        let ting = FakeTing { symbols: [("dup".into(), answer)].into(), ..Default::default() };
        let got = match resolve_symbol(&ting, Path::new("/repo"), "dup") {
            Ok(found) => Ok(found),
            Err(EditSymbolRefusal::Answer { cause, outcome, reason, candidates }) => Err((cause, outcome, reason, candidates)),
            Err(EditSymbolRefusal::Disk(error)) => panic!("{name}: disk error {error:?}"),
        };
        let want = want.map_err(|(cause, outcome, reason, candidates)| (cause, outcome, reason.to_string(), candidates));
        assert_eq!(got, want, "{name}");
    }
}
