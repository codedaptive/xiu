// codechi:test zit
use super::import_changes::{go_import_changes, import_changes};
use super::move_input_tests::{input, refs, source};
use super::move_outcome::MoveOutcome;
use super::move_refusal::MoveRefusal;
use super::move_refusal_kind::MoveRefusalKind;
use crate::ImportEdit;
use std::collections::BTreeMap;
use ting::{ImportLine, PlaceKind, ReferencePlace, ReferencesAnswer};

#[test]
fn go_import_changes_source_evidence() {
    let mut symbol = source();
    symbol.id = "a.rs::F".into();
    symbol.name = "F".into();
    symbol.start_line = 3;
    symbol.end_line = 3;
    let mut facts = input(&symbol);
    facts.language = "go";
    facts.modules.get_mut("a.rs").unwrap().module_path = Some("m/old".into());
    let target = facts.modules.get_mut("b.rs").unwrap();
    target.module_path = Some("m/new".into());
    target.package_name = Some("helpers".into());
    facts.importers.insert(symbol.file.clone());
    let header = "package old\nimport \"m/other\"\nfunc F() { F() }\n";
    facts.contents.insert(symbol.file.clone(), format!("{header}func call() {{ helpers.F(); F() }}\n"));
    facts.imports.insert(symbol.file.clone(), vec![ImportLine {
        line: 2, text: "import \"m/other\"".into(), names: vec![], from: Some("m/other".into()),
    }]);
    let call = |line, col| ReferencePlace {
        file: symbol.file.clone(), kind: PlaceKind::Use, line, col, end_col: col + 1, verified: true,
    };
    let id = symbol.id.as_str();
    for (case, item, places, bare) in [
        ("import only", id, vec![ReferencePlace { kind: PlaceKind::Import, ..call(2, 8) }], false),
        ("recursive call inside cut", id, vec![call(3, 11)], false),
        ("different item", "a.rs::other", vec![call(4, 27)], false),
        ("other file", id, vec![ReferencePlace { file: "b.rs".into(), ..call(4, 27) }], false),
        ("name only", id, vec![ReferencePlace { verified: false, ..call(4, 27) }], false),
        ("remaining bare call", id, vec![call(4, 27)], true),
        ("bare after qualified", id, vec![call(4, 22), call(4, 27)], true),
        ("bare first in answer", id, vec![call(4, 27), call(4, 22)], true),
    ] {
        let answer = ReferencesAnswer { id: item.into(), places, ..refs() };
        let error = go_import_changes(&facts, &answer, 3..=3).expect_err(case);
        assert_eq!(error.outcome, MoveOutcome::Refused, "{case}");
        assert_eq!(error.kind, Some(MoveRefusalKind::ImportRefused), "{case}");
        let reason = error.reason.to_lowercase();
        assert!(reason.starts_with("a.rs:") && if bare {
            reason.contains("bare")
        } else {
            reason.contains("verified") || reason.contains("evidence")
        }, "{case}: {error:?}");
    }
    facts.contents.insert(symbol.file.clone(), format!("{header}func call() {{ helpers.F() }}\n"));
    let answer = ReferencesAnswer { id: id.into(), places: vec![call(3, 11), call(4, 22)], ..refs() };
    assert_eq!(go_import_changes(&facts, &answer, 3..=3), Ok(BTreeMap::from([(
        symbol.file.clone(), vec![ImportEdit::InsertAfter { line: 1, text: "import \"m/new\"".into() }],
    )])));
}

#[test]
fn import_changes_rows() {
    let symbol = source();
    let import = ImportLine {
        line: 2, text: "use new_lib::b::f;".into(), names: vec!["f".into()],
        from: Some("new_lib::b".into()),
    };
    let rows = [
        ("insert", "rust", false, Ok(vec![ImportEdit::InsertAfter {
            line: 1, text: "use new_lib::b::f;".into(),
        }])),
        ("attributed use", "rust", true, Err(MoveRefusal {
            outcome: MoveOutcome::Refused, kind: Some(MoveRefusalKind::ImportRefused),
            policy: None, reason: "a.rs: line 2: an attributed use of the new module cannot be rewritten safely; nothing was changed".into(),
        })),
        ("unsupported language", "java", true, Err(MoveRefusal {
            outcome: MoveOutcome::Unavailable, kind: None, policy: None, reason: "a.rs: not supported for java yet".into(),
        })),
        ("unsupported language typescript", "typescript", true, Err(MoveRefusal {
            outcome: MoveOutcome::Unavailable, kind: None, policy: None, reason: "a.rs: not supported for typescript yet".into(),
        })),
    ];
    for (name, language, has_import, expected) in rows {
        let mut a = input(&symbol);
        a.language = language;
        a.modules.get_mut("b.rs").unwrap().crate_name = Some("new_lib".into());
        let imports = if has_import { std::slice::from_ref(&import) } else { &[] };
        let lines: &[&str] = if has_import { &["#[cfg(test)]", "use new_lib::b::f;"] } else { &["//! module"] };
        assert_eq!(import_changes(&a, "a.rs", imports, lines), expected, "{name}");
    }
}
