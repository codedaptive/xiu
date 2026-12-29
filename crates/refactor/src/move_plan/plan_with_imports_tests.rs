// codechi:test zit
use super::move_input_tests::{input, placed, refs, source};
use super::plan_move_swift_tests::swift_input;
use crate::{MoveWrite, plan_move};
use ting::{FileSymbol, ImportLine, ReferencesAnswer, SymbolPlace};

const WHOLE_IDENTIFIER_ROWS: [(&str, &str, &str, bool); 9] = [
    ("typescript", "$helper", "$helper", true),
    ("tsx", "$helper", "$helper", true),
    ("javascript", "$helper", "$helper", true),
    ("jsx", "$helper", "$helper", true),
    ("typescript", "$helper", "helper", false),
    ("tsx", "helper", "$helper", false),
    ("typescript", "cafe\u{301}", "cafe\u{301}", true),
    ("typescript", "cafe\u{301}", "cafe", false),
    ("rust", "$helper", "helper", true),
];

#[test]
fn plan_move_whole_identifier_a2_rows() {
    for (language, used, candidate, refused) in WHOLE_IDENTIFIER_ROWS {
        let text = format!("const {candidate} = 1;\nfunction f() {{ {used}(); }}\n");
        let mut symbol = source();
        placed(&mut symbol, &text);
        let mut facts = input(&symbol);
        facts.language = language;
        facts.modules.get_mut(facts.target).unwrap().hash = Some("old".into());
        facts.contents.insert(symbol.file.clone(), text);
        facts.contents.insert(facts.target.into(), String::new());
        facts.symbols.get_mut(&symbol.file).unwrap().push(FileSymbol {
            id: format!("a.rs::{candidate}"), name: candidate.into(), kind: "function".into(),
            start_line: 1, end_line: 1, start_byte: 0, end_byte: 0,
        });
        let result = plan_move(&facts, &refs());
        if refused {
            let error = result.unwrap_err();
            assert_eq!(error.outcome, crate::MoveOutcome::Refused, "{language} {used} {candidate}");
            assert_eq!(error.reason, format!("a.rs:1: moved text uses {candidate}"));
        } else {
            assert!(result.is_ok(), "{language} {used} {candidate}: {result:?}");
        }
    }
}

#[test]
fn plan_move_whole_identifier_c2_rows() {
    for (language, used, imported, selected) in WHOLE_IDENTIFIER_ROWS {
        let (header, moved) = if language == "rust" {
            (format!("use pkg::{imported};"), format!("fn f() {{ m!({used}); }}"))
        } else {
            (
                format!("import {{ {imported} }} from 'pkg';"),
                format!("function f() {{ {used}(); }}"),
            )
        };
        let text = format!("{header}\n{moved}\n");
        let mut symbol = source();
        placed(&mut symbol, &text);
        let mut facts = input(&symbol);
        facts.language = language;
        facts.modules.get_mut(facts.target).unwrap().hash = Some("old".into());
        facts.contents.insert(symbol.file.clone(), text);
        facts.contents.insert(facts.target.into(), String::new());
        facts.imports.get_mut(&symbol.file).unwrap().push(ImportLine {
            line: 1, text: header.clone(), names: vec![imported.into()], from: Some("pkg".into()),
        });
        let writes = plan_move(&facts, &refs()).unwrap();
        let target = writes.iter().find(|write| write.path == facts.target).unwrap();
        let expected = if selected { format!("{header}\n\n{moved}\n") } else { format!("{moved}\n") };
        assert_eq!(target.text, expected, "{language} {used} {imported}");
    }
}

#[test]
fn plan_with_imports_does_not_copy_the_destinations_own_import() {
    let mut symbol = SymbolPlace { id: "Work.swift::f".into(), file: "Work.swift".into(), ..source() };
    let old = "import func Utilities.g\npublic func f() { g() }\n";
    placed(&mut symbol, old);
    let mut facts = swift_input(&symbol, &[
        ("Work.swift", "Core", old), ("Tools.swift", "Utilities", "public func g() {}\n"),
    ]);
    facts.imports.insert(symbol.file.clone(), vec![ImportLine {
        line: 1, text: "import func Utilities.g".into(), names: vec!["g".into()], from: Some("Utilities".into()),
    }]);
    let answer = ReferencesAnswer { id: symbol.id.clone(), ..refs() };
    assert_eq!(plan_move(&facts, &answer), Ok(vec![
        MoveWrite { path: "Tools.swift".into(), text: "public func g() {}\n\npublic func f() { g() }\n".into() },
        MoveWrite { path: "Work.swift".into(), text: "import func Utilities.g\n".into() },
    ]));
}
