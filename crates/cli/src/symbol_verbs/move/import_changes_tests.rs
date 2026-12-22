// codechi:test zut
use super::import_changes;
use super::move_ting_answers_tests::{answers, source};
use crate::answer::{Outcome, RefusalKind};
use refactor::ImportEdit;

#[test]
fn importer_edits_and_refusals() {
    let symbol = source();
    let mut a = answers(&symbol);
    a.modules.get_mut("b.rs").unwrap().crate_name = Some("new_lib".into());
    assert_eq!(import_changes(&a, "a.rs", &[], &["//! module"]).unwrap(),
        [ImportEdit::InsertAfter { line: 1, text: "use new_lib::b::f;".into() }]);

    let import = ting::ImportLine {
        line: 2, text: "use new_lib::b::f;".into(), names: vec!["f".into()], from: Some("new_lib::b".into()),
    };
    for (language, outcome, kind) in [
        ("rust", Outcome::Refused, Some(RefusalKind::ImportRefused)),
        ("go", Outcome::Unavailable, None),
    ] {
        a.language = language;
        let answer = import_changes(&a, "a.rs", std::slice::from_ref(&import),
            &["#[cfg(test)]", "use new_lib::b::f;"]).unwrap_err();
        assert_eq!((answer.outcome, answer.kind), (outcome, kind), "{language}");
    }
}
