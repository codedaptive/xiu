// codechi:test zit
use super::apply_line_edits;
use super::move_input_tests::{input, source};
use super::move_outcome::MoveOutcome;
use super::move_refusal::MoveRefusal;
use super::move_refusal_kind::MoveRefusalKind;
use super::target_changes::target_changes;
use std::collections::BTreeMap;
use ting::ImportLine;

#[test]
fn target_changes_rows() {
    let symbol = source();
    let rows = [
        ("rust crate root", "rust", true, "", false, Err(MoveRefusal {
            outcome: MoveOutcome::Refused, kind: Some(MoveRefusalKind::TargetRefused),
            policy: None, reason: "b.rs: the target is a crate root, which has no parent module to declare it in; nothing was changed".into(),
        })),
        ("go crate root", "go", true, "", false, Err(MoveRefusal {
            outcome: MoveOutcome::Unavailable, kind: None, policy: None, reason: "b.rs: not supported for go yet".into(),
        })),
        ("typescript crate root", "typescript", true, "", false, Err(MoveRefusal {
            outcome: MoveOutcome::Unavailable, kind: None, policy: None, reason: "b.rs: not supported for typescript yet".into(),
        })),
        ("go insert after package clause", "go", false, "// package no\r\npackage b\r\nfunc g() {}", false,
            Ok("// package no\r\npackage b\r\nuse x;\r\nfunc g() {}\r\n\r\npub fn f() {}\r\n")),
        ("go empty file has no package clause", "go", false, "", false, Err(MoveRefusal {
            outcome: MoveOutcome::Refused, kind: Some(MoveRefusalKind::ImportRefused),
            policy: None, reason: "b.rs: a Go file with no package clause cannot be rewritten safely; nothing was changed".into(),
        })),
        ("insert after docs", "rust", false, "//! docs\r\nfn g() {}", false,
            Ok("//! docs\r\nuse x;\r\nfn g() {}\r\n\r\npub fn f() {}\r\n")),
        ("insert after import", "rust", false, "use z;\r\nfn g() {}", true,
            Ok("use z;\r\nuse x;\r\nfn g() {}\r\n\r\npub fn f() {}\r\n")),
    ];
    for (name, language, root, old, has_import, expected) in rows {
        let mut a = input(&symbol);
        a.language = language;
        let target = a.modules.get_mut("b.rs").unwrap();
        if root { target.parent = None; } else { target.hash = Some("target".into()); }
        if has_import {
            a.imports.insert("b.rs".into(), vec![ImportLine {
                line: 1, text: "use z;".into(), names: vec!["z".into()], from: Some(String::new()),
            }]);
        }
        let mut edits = BTreeMap::new();
        let headers = if root { vec![] } else { vec!["use x;".into()] };
        let result = target_changes(&a, &old.lines().collect::<Vec<_>>(),
            headers, &["pub fn f() {}"], &mut edits);
        match expected {
            Ok(text) => {
                assert_eq!(result, Ok(()), "{name}");
                let actual = apply_line_edits(old, edits.remove("b.rs").unwrap(), "\r\n").unwrap();
                assert_eq!(actual, text, "{name}");
            }
            Err(refusal) => assert_eq!(result, Err(refusal), "{name}"),
        }
    }
}
