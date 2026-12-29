// codechi:test zut
use super::{move_ting_answers, MoveAnswers};
use crate::answer::Outcome;
use ting::FakeTing;
use std::path::Path;
use ting::{Completeness, FileImports, FileModulePath, FileSymbols, ImportsAnswer, ModulePathAnswer,
    ReferencesAnswer, SymbolPlace, SymbolsInAnswer};

pub(super) fn source() -> SymbolPlace {
    SymbolPlace { id: "a.rs::f".into(), file: "a.rs".into(), name: "f".into(), kind: "function".into(),
        start_line: 2, end_line: 2, start_byte: 8, end_byte: 21, hash: "old".into() }
}

pub(super) fn refs() -> ReferencesAnswer {
    ReferencesAnswer { id: "a.rs::f".into(), files: vec![], places: vec![],
        completeness: Completeness { complete: true, reasons: vec![] } }
}

fn fake() -> FakeTing {
    let mut fake = FakeTing::default();
    for (file, module, hash) in [("a.rs", "crate::a", Some("old")), ("b.rs", "crate::b", None)] {
        fake.module_paths.insert((file.into(), "rust".into()), Ok(ModulePathAnswer::Found(FileModulePath {
            file: file.into(), hash: hash.map(String::from), language: "rust".into(), module_path: Some(module.into()),
            crate_name: Some("lib".into()), parent: Some("lib.rs".into()), ..Default::default()
        })));
    }
    fake.imports.insert("a.rs".into(), Ok(ImportsAnswer::Found(FileImports {
        file: "a.rs".into(), hash: Some("old".into()), imports: vec![], not_indexed: None, files: None,
    })));
    fake.symbols_in.insert("a.rs".into(), Ok(SymbolsInAnswer::Found(FileSymbols {
        file: "a.rs".into(), hash: "old".into(), symbols: vec![],
    })));
    fake
}

pub(super) fn answers(source: &SymbolPlace) -> MoveAnswers<'_> {
    move_ting_answers(Path::new("."), &fake(), source, "b.rs", "rust", &refs()).unwrap()
}

#[test]
fn answers_stop_before_planning() {
    let mut fake = fake();
    let ask = |fake: &FakeTing| move_ting_answers(Path::new("."), fake, &source(), "b.rs", "rust", &refs())
        .err().map(|e| e.outcome);
    assert_eq!(ask(&fake), None);
    fake.symbols_in.insert("a.rs".into(), Ok(SymbolsInAnswer::Stale { hash: "new".into() }));
    assert_eq!(ask(&fake), Some(Outcome::Stale));
    fake.symbols_in.insert("a.rs".into(), Ok(SymbolsInAnswer::NotFound { message: "gone".into() }));
    assert_eq!(ask(&fake), Some(Outcome::Refused));
    fake.imports.insert("a.rs".into(), Ok(ImportsAnswer::Unsupported { reason: "unsupported".into() }));
    assert_eq!(ask(&fake), Some(Outcome::Unavailable));
    fake.module_paths.insert(("b.rs".into(), "rust".into()), Ok(ModulePathAnswer::Unsupported { reason: "no".into() }));
    assert_eq!(ask(&fake), Some(Outcome::Unavailable));
}

#[path = "move_ting_answers_integration.rs"]
mod integration;
