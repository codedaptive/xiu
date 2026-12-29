// codechi:test zit
use super::plan_move_go_tests::check_existing_move;
use super::move_input_tests::{input, placed, refs, source};
use crate::{MoveInput, MoveOutcome, MoveWrite, plan_move};
use ting::{FileModulePath, FileSymbol, ImportLine, PlaceKind, ReferencePlace, SymbolPlace};

#[test]
fn plan_move_swift_rows() {
    let old = ("core/Work.swift", Some("Core"), "func keep() {}\npublic func f() {}\n");
    let new = ("lib/Tools.swift", Some("Utilities"), "public func other() {}\n");
    let client = ("app/Use.swift", Some("Client"), "@testable import func Core.f\nfunc call() { f() }\n");
    let import = ImportLine {
        line: 1, text: "@testable import func Core.f".into(), names: vec!["f".into()], from: Some("Core".into()),
    };
    let outside = ("Outside.swift", None, "func other() {}\n");
    for (target, caller, expected) in [
        (new, Some((client, import)), Ok(vec![
            MoveWrite { path: "app/Use.swift".into(),
                text: "@testable import func Utilities.f\nfunc call() { f() }\n".into() },
            MoveWrite { path: "core/Work.swift".into(), text: "func keep() {}\n".into() },
            MoveWrite { path: "lib/Tools.swift".into(), text: "public func other() {}\n\npublic func f() {}\n".into() },
        ])),
        (outside, None, Err("Outside.swift: no module path")),
    ] {
        check_existing_move("swift", "f", old, target, caller, expected);
    }
}

pub(super) fn swift_input<'a>(symbol: &'a SymbolPlace, files: &[(&str, &str, &str)]) -> MoveInput<'a> {
    MoveInput {
        language: "swift", target: "Tools.swift",
        modules: files.iter().map(|&(file, module, _)| (file.into(), FileModulePath {
            file: file.into(), module_path: Some(module.into()), language: "swift".into(),
            hash: Some("old".into()), ..Default::default()
        })).collect(),
        contents: files.iter().map(|&(file, _, text)| (file.into(), text.into())).collect(),
        imports: files.iter().map(|&(file, _, _)| (file.into(), vec![])).collect(),
        symbols: files.iter().map(|&(file, _, _)| (file.into(), vec![])).collect(),
        ..input(symbol)
    }
}

#[test]
fn plan_move_swift_verified_uses() {
    let mut symbol = SymbolPlace { id: "Work.swift::f".into(), file: "Work.swift".into(), ..source() };
    let old = "func keep() {}\npublic func f() { f() }\n";
    placed(&mut symbol, old);
    let mut facts = swift_input(&symbol, &[
        ("Work.swift", "Core", old),
        ("Tools.swift", "Utilities", "import func Core.f\nfunc g() { f() }\n"),
        ("Client.swift", "App", "@testable import Core // keep\nfunc g() { f() }\n"),
        ("Already.swift", "App", "import Utilities\nfunc g() { f() }\n"),
        ("Sibling.swift", "Core", "func g() { f() }\n"),
        ("Local.swift", "Utilities", "func g() { f() }\n"),
        ("Guess.swift", "Core", "func g() { f() }\n"),
    ]);
    for (file, text, name, from) in [
        ("Tools.swift", "import func Core.f", "f", Some("Core")),
        ("Client.swift", "@testable import Core // keep", "Core", None),
        ("Already.swift", "import Utilities", "Utilities", None),
    ] {
        facts.imports.insert(file.into(), vec![ImportLine {
            line: 1, text: text.into(), names: vec![name.into()], from: from.map(String::from),
        }]);
    }
    facts.importers = ["Work.swift", "Client.swift", "Already.swift", "Guess.swift"].map(String::from).into();
    let mut answer = refs();
    answer.id.clone_from(&symbol.id);
    for (file, line, col, verified) in [
        ("Work.swift", 2, 18, true), ("Tools.swift", 2, 11, true), ("Client.swift", 2, 11, true),
        ("Already.swift", 2, 11, true), ("Sibling.swift", 1, 11, true), ("Local.swift", 1, 11, true),
        ("Guess.swift", 1, 11, false),
    ] {
        answer.places.push(ReferencePlace {
            file: file.into(), line, col, end_col: col + 1, kind: PlaceKind::Use, verified,
        });
    }
    assert_eq!(plan_move(&facts, &answer), Ok(vec![
        MoveWrite { path: "Client.swift".into(),
            text: "@testable import Core // keep\nimport Utilities\nfunc g() { f() }\n".into() },
        MoveWrite { path: "Sibling.swift".into(), text: "import Utilities\nfunc g() { f() }\n".into() },
        MoveWrite { path: "Tools.swift".into(), text: "func g() { f() }\n\npublic func f() { f() }\n".into() },
        MoveWrite { path: "Work.swift".into(), text: "func keep() {}\n".into() },
    ]));
}

#[test]
fn plan_move_swift_source_use_survives_cut() {
    let mut symbol = SymbolPlace { id: "Work.swift::f".into(), file: "Work.swift".into(), ..source() };
    let old = "func g() { f() }\npublic func f() {}\n";
    placed(&mut symbol, old);
    let facts = swift_input(&symbol, &[("Work.swift", "Core", old), ("Tools.swift", "Utilities", "")]);
    let mut answer = refs();
    answer.id.clone_from(&symbol.id);
    answer.places.push(ReferencePlace {
        file: symbol.file.clone(), line: 1, col: 11, end_col: 12, kind: PlaceKind::Use, verified: true,
    });
    assert_eq!(plan_move(&facts, &answer), Ok(vec![
        MoveWrite { path: "Tools.swift".into(), text: "public func f() {}\n".into() },
        MoveWrite { path: "Work.swift".into(), text: "import Utilities\nfunc g() { f() }\n".into() },
    ]));
}

#[test]
fn plan_move_swift_member_dependency_evidence() {
    for access in ["private", "fileprivate"] {
        let mut symbol = SymbolPlace { id: "Work.swift::f".into(), file: "Work.swift".into(), ..source() };
        let old = format!(
            "struct A {{ {access} var secret: Int }}\npublic func f(_ b: B) -> Int {{ b.secret }}\nfunc caller(_ b: B) -> Int {{ f(b) }}\n"
        );
        placed(&mut symbol, &old);
        let input = swift_input(&symbol, &[
            ("Work.swift", "Core", &old), ("Tools.swift", "Core", ""),
            ("Other.swift", "Core", "struct B { var secret: Int }\n"),
        ]);
        let mut source_answer = refs();
        source_answer.id.clone_from(&symbol.id);
        source_answer.places = vec![
            ReferencePlace { file: "Work.swift".into(), line: 2, col: 12, end_col: 13,
                kind: PlaceKind::Definition, verified: true },
            ReferencePlace { file: "Work.swift".into(), line: 3, col: 29, end_col: 30,
                kind: PlaceKind::Use, verified: true },
        ];
        let error = plan_move(&input, &source_answer).unwrap_err();
        assert_eq!(error.outcome, MoveOutcome::Refused, "{access}");
        assert!(error.reason.contains("secret") && error.reason.contains("Tools.swift"), "{error:?}");

        let mut dependency_answer = refs();
        dependency_answer.id = "Other.swift::B::secret".into();
        dependency_answer.places = vec![
            ReferencePlace { file: "Other.swift".into(), line: 1, col: 15, end_col: 21,
                kind: PlaceKind::Definition, verified: true },
            ReferencePlace { file: "Work.swift".into(), line: 2, col: 33, end_col: 39,
                kind: PlaceKind::Use, verified: true },
        ];
        assert_eq!(crate::plan_move_swift(&input, &source_answer, &[dependency_answer]), Ok(vec![
            MoveWrite { path: "Tools.swift".into(), text: "public func f(_ b: B) -> Int { b.secret }\n".into() },
            MoveWrite { path: "Work.swift".into(), text: format!(
                "struct A {{ {access} var secret: Int }}\nfunc caller(_ b: B) -> Int {{ f(b) }}\n"
            ) },
        ]), "{access}");
    }
}

#[test]
fn plan_move_swift_inaccessible_binding_refuses_all_writes() {
    for (access, destination) in [("private", "Core"), ("fileprivate", "Utilities")] {
        let mut symbol = SymbolPlace { id: "Work.swift::f".into(), file: "Work.swift".into(), ..source() };
        let helper = format!("{access} func hidden() {{}}");
        let old = format!("{helper}\npublic func f() {{ hidden() }}\n");
        placed(&mut symbol, &old);
        let mut facts = swift_input(&symbol, &[("Work.swift", "Core", &old), ("Tools.swift", destination, "")]);
        facts.symbols.get_mut("Work.swift").unwrap().push(FileSymbol {
            id: "Work.swift::hidden".into(), name: "hidden".into(), kind: "function".into(),
            start_line: 1, end_line: 1, start_byte: 0, end_byte: u64::try_from(helper.len()).unwrap(),
        });
        let mut answer = refs();
        answer.id.clone_from(&symbol.id);
        let error = plan_move(&facts, &answer).unwrap_err();
        assert_eq!(error.outcome, MoveOutcome::Refused, "{access}");
        assert!(error.reason.contains("hidden") && error.reason.contains("Tools.swift"), "{error:?}");
    }
}
