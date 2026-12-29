// codechi:test zut
use crate::*;
use std::path::Path;

fn place(file: &str, name: &str, line: u32, start_byte: u64, end_byte: u64) -> SymbolPlace {
    SymbolPlace {
        id: format!("{file}::{name}"), name: name.into(), kind: "function".into(), file: file.into(),
        start_line: line, end_line: line, start_byte, end_byte, hash: "abc".into(),
    }
}

#[test]
fn ting_contract_accepts_fixture_answers() {
    let mut fake = FakeTing::default();
    let plus = place("src/lib.rs", "plus_one", 3, 34, 70);
    let caller = place("src/lib.rs", "caller", 4, 71, 117);
    let duplicate = place("src/lib.rs", "duplicate", 5, 118, 139);
    fake.symbols.insert("plus_one".into(), Ok(SymbolAnswer::Found(FoundSymbol {
        place: plus.clone(), source: "fn plus_one(x: i32) -> i32 { x + 1 }".into(),
    })));
    fake.symbols.insert("duplicate".into(), Ok(SymbolAnswer::Ambiguous(vec![
        duplicate.clone(), place("src/other.rs", "duplicate", 1, 0, 21),
    ])));
    fake.symbols.insert("nope_nothing".into(), Ok(SymbolAnswer::NotFound { message: "missing".into() }));
    fake.symbols_in.insert("src/lib.rs".into(), Ok(SymbolsInAnswer::Found(FileSymbols {
        file: "src/lib.rs".into(), hash: "abc".into(),
        symbols: [plus, caller, duplicate].into_iter().map(|p| FileSymbol {
            id: p.id, name: p.name, kind: p.kind, start_line: p.start_line, end_line: p.end_line,
            start_byte: p.start_byte, end_byte: p.end_byte,
        }).collect(),
    })));
    fake.symbols_in.insert("src/missing.rs".into(), Ok(SymbolsInAnswer::NotFound { message: "missing".into() }));
    fake.parse = Some(Ok(ParseCheckAnswer::Parses));
    fake.parse_checks.insert(b"fn broken( {".to_vec(), Ok(ParseCheckAnswer::Errors(vec![
        SyntaxError { line: 1, col: 10, message: "missing parameter".into() },
    ])));
    let files = vec![FileHash { file: "src/lib.rs".into(), hash: Some("abc".into()), stale: false }];
    let completeness = Completeness { complete: true, reasons: vec![] };
    fake.references.insert("src/lib.rs::plus_one".into(), Ok(Lookup::Answered(ReferencesAnswer {
        id: "src/lib.rs::plus_one".into(), files: files.clone(), completeness: completeness.clone(),
        places: vec![ReferencePlace {
            file: "src/lib.rs".into(), line: 4, col: 32, end_col: 40, kind: PlaceKind::Use, verified: true,
        }],
    })));
    fake.references.insert("nope_nothing".into(), Ok(Lookup::NotFound { message: "missing".into() }));
    fake.reachable.insert("src/lib.rs::plus_one".into(), Ok(Lookup::Answered(ReachableAnswer {
        id: "src/lib.rs::plus_one".into(), reached: true, from_outside: false,
        by: vec![ReachedBy {
            id: Some("src/lib.rs::caller".into()), file: "src/lib.rs".into(), line: 4, kind: ReachKind::Call,
        }], files: files.clone(), completeness: completeness.clone(),
    })));
    fake.orphaned_by.insert(vec!["src/lib.rs::caller".into()], Ok(Lookup::Answered(OrphanedByAnswer {
        ids: vec!["src/lib.rs::caller".into()], files: files.clone(), completeness: completeness.clone(),
        orphaned: vec![Orphan {
            id: "src/lib.rs::plus_one".into(), name: "plus_one".into(), kind: "function".into(),
            file: "src/lib.rs".into(), start_line: 3, end_line: 3,
        }],
    })));
    fake.orphaned_by.insert(vec!["nope_nothing".into()], Ok(Lookup::NotFound { message: "missing".into() }));
    fake.module_paths.insert(("src/other.rs".into(), "rust".into()), Ok(ModulePathAnswer::Found(FileModulePath {
        file: "src/other.rs".into(), hash: Some("def".into()), language: "rust".into(),
        module_path: Some("crate::other".into()), crate_name: Some("fixture".into()), package_name: None,
        parent: Some("src/lib.rs".into()), files: None,
    })));
    fake.imports.insert("src/lib.rs".into(), Ok(ImportsAnswer::Found(FileImports {
        file: "src/lib.rs".into(), hash: Some("abc".into()), not_indexed: None, files: None,
        imports: vec![ImportLine {
            line: 1, text: "use std::cmp::max;".into(), names: vec!["max".into()], from: Some("std::cmp".into()),
        }],
    })));
    fake.inline_checks.insert("src/lib.rs::plus_one".into(), Ok(InlineCheckLookup::Checked(Lookup::Answered(
        InlineCheckAnswer {
            id: "src/lib.rs::plus_one".into(), files, completeness: Some(completeness),
            verdict: InlineVerdict::Inlinable {
                body: "x + 1".into(), params: vec![InlineParam { name: Some("x".into()), text: "x: i32".into() }],
            },
            call_sites: vec![CallSite {
                file: "src/lib.rs".into(), line: 4, col: 32, end_col: 40,
                verified: true, side_effects: false, kind: None,
            }],
        },
    ))));
    ting_contract(&fake, Path::new("repo"));
    assert_eq!(*fake.changed.borrow(), [["src/lib.rs"]]);
}

#[test]
fn ting_contract_rejects_unavailable() {
    let rows = [
        ("all parts unavailable", true, vec![], [false, false, false], "answers: unavailable A"),
        ("part A unavailable", false, vec![Part::A], [false, true, true], "answers: unavailable A"),
        ("part B unavailable", false, vec![Part::B], [true, false, true], "answers: unavailable B"),
        ("part C unavailable", false, vec![Part::C], [true, true, false], "answers: unavailable C"),
    ];
    for (case, unavailable, unavailable_parts, expected, expected_message) in rows {
        let fake = FakeTing { unavailable, unavailable_parts, ..Default::default() };
        assert_eq!(
            [fake.answers(Part::A), fake.answers(Part::B), fake.answers(Part::C)],
            expected, "{case}"
        );
        let message = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            ting_contract(&fake, Path::new("repo"));
        })).unwrap_err().downcast::<String>().unwrap();
        assert!(message.contains(expected_message), "{case}: {message}");
    }
}
