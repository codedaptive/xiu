// codechi:test zit
use super::move_input_tests::{placed, refs, source};
use super::plan_move_swift_tests::swift_input;
use crate::{MoveWrite, plan_move};
use ting::{ImportLine, ReferencesAnswer, SymbolPlace};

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
