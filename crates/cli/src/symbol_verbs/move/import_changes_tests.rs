// codechi:test rit
use super::import_changes;
use super::move_ting_answers_tests::{answers, source};
use refactor::ImportEdit;

#[test]
fn importer_outside_the_new_crate() {
    let symbol = source();
    let mut a = answers(&symbol);
    a.modules.get_mut("b.rs").unwrap().crate_name = Some("new_lib".into());
    assert_eq!(import_changes(&a, "a.rs", &[], &["//! module"]).unwrap(),
        [ImportEdit::InsertAfter { line: 1, text: "use new_lib::b::f;".into() }]);
}
