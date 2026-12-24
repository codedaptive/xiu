// codechi:test zut
use super::{member_columns, TingReachAnswers};
use crate::answer::{Outcome, RefusalKind};
use std::path::Path;
use ting::{FakeTing, FoundSymbol, Orphan, SymbolAnswer, SymbolPlace};

#[test]
fn member_columns_use_the_version_named_by_the_place() {
    let member = Orphan {
        id: "a.py::f".into(), file: "a.py".into(), name: "f".into(), kind: "function".into(),
        start_line: 1, end_line: 2,
    };
    let place = SymbolPlace {
        id: member.id.clone(), file: member.file.clone(), name: member.name.clone(), kind: member.kind.clone(),
        start_line: 2, end_line: 3, start_byte: 5, end_byte: 23, hash: "original".into(),
    };
    for (case, expected) in [
        ("root", Ok((2, 8))),
        ("found", Ok((2, 8))),
        ("missing", Err((Outcome::Refused, "a.py: absent"))),
        ("not_indexed", Err((Outcome::Unavailable, "a.py is not in Ting's index"))),
        ("ambiguous", Err((Outcome::Refused, "a.py: a.py::f names 2"))),
        ("stale", Err((Outcome::Stale, "a.py: stale hash"))),
        ("unseen", Err((Outcome::Stale, "a.py: stale hash"))),
    ] {
        let mut ting = FakeTing::default();
        let lookup = match case {
            "missing" => SymbolAnswer::NotFound { message: "absent".into() },
            "not_indexed" => SymbolAnswer::NotIndexed { id: "a.py::f".into(), file: "a.py".into(), hash: "h".into() },
            "ambiguous" => SymbolAnswer::Ambiguous(vec![place.clone(), place.clone()]),
            "stale" => SymbolAnswer::Stale { hash: "new".into() },
            "root" => SymbolAnswer::NotFound { message: "already resolved".into() },
            _ => SymbolAnswer::Found(FoundSymbol { place: place.clone(), source: "def f():\r\n    pass".into() }),
        };
        ting.symbols.insert(member.id.clone(), Ok(lookup));
        let answers = TingReachAnswers {
            repo: Path::new("."), ting: &ting, members: Default::default(), files: Default::default(),
            places: Default::default(), seen: Default::default(), unverified: Default::default(), problem: Default::default(),
        };
        if case == "root" {
            answers.places.borrow_mut().insert(member.id.clone(), place.clone());
        }
        if case != "unseen" {
            answers.seen.borrow_mut().insert("original".into(), b"x\r\n  def f():\r\n    pass\r\n".to_vec());
        }
        let result = member_columns(&answers, &member);
        match expected {
            Ok(columns) => {
                assert_eq!(result.unwrap(), columns, "{case}");
                assert!(answers.places.borrow().contains_key(&member.id), "{case}");
            }
            Err((outcome, prefix)) => {
                let answer = result.unwrap_err();
                assert_eq!(answer.outcome, outcome, "{case}");
                if case == "not_indexed" {
                    assert_eq!(answer.kind, Some(RefusalKind::NotIndexed));
                    assert_eq!(answer.next, "change a.py with edit-file, which needs no symbol answer");
                    assert_eq!(answer.reason.as_deref(), Some("a.py is not in Ting's index"));
                } else {
                    assert!(answer.reason.unwrap().starts_with(prefix), "{case}");
                }
            }
        }
    }
}
