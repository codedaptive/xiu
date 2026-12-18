// codechi:test zut
use super::move_ting_answers_tests::{answers, source};
use super::{apply_line_edits, target_changes, MoveFiles};
use crate::answer::{Outcome, RefusalKind};
use std::collections::BTreeMap;
use ting::ImportLine;

#[test]
fn target_insertion_append_and_refusal() {
    let symbol = source();
    let mut root = answers(&symbol);
    root.modules.get_mut("b.rs").unwrap().parent = None;
    for (language, outcome, kind) in [
        ("rust", Outcome::Refused, Some(RefusalKind::TargetRefused)),
        ("go", Outcome::Unavailable, None),
    ] {
        root.language = language;
        let answer = target_changes(&root, &MoveFiles::default(), &[], vec![], &["pub fn f() {}"],
            &mut BTreeMap::new()).unwrap_err();
        assert_eq!((answer.outcome, answer.kind), (outcome, kind), "{language}");
    }

    let mut a = answers(&symbol);
    a.modules.get_mut("b.rs").unwrap().hash = Some("target".into());
    for (old, has_import, expected) in [
        ("//! docs\r\nfn g() {}", false, "//! docs\r\nuse x;\r\nfn g() {}\r\n\r\npub fn f() {}\r\n"),
        ("use z;\r\nfn g() {}", true, "use z;\r\nuse x;\r\nfn g() {}\r\n\r\npub fn f() {}\r\n"),
    ] {
        let imports = has_import.then(|| ImportLine { line: 1, text: "use z;".into(), names: vec!["z".into()],
            from: Some(String::new()) });
        a.imports.insert("b.rs".into(), imports.into_iter().collect());
        let mut edits = BTreeMap::new();
        target_changes(&a, &MoveFiles::default(), &old.lines().collect::<Vec<_>>(), vec!["use x;".into()],
            &["pub fn f() {}"], &mut edits).unwrap();
        let result = apply_line_edits(old, edits.remove("b.rs").unwrap(), files::Eol::Crlf).unwrap();
        assert_eq!(result, expected);
    }
}
