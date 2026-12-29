// codechi:test zit
use super::import_changes::import_changes;
use super::move_input_tests::{input, source};
use super::move_outcome::MoveOutcome;
use super::move_refusal::MoveRefusal;
use super::move_refusal_kind::MoveRefusalKind;
use crate::ImportEdit;
use ting::ImportLine;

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
            reason: "a.rs: line 2: an attributed use of the new module cannot be rewritten safely; nothing was changed".into(),
        })),
        ("unsupported language", "java", true, Err(MoveRefusal {
            outcome: MoveOutcome::Unavailable, kind: None, reason: "a.rs: not supported for java yet".into(),
        })),
        ("unsupported language typescript", "typescript", true, Err(MoveRefusal {
            outcome: MoveOutcome::Unavailable, kind: None, reason: "a.rs: not supported for typescript yet".into(),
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
