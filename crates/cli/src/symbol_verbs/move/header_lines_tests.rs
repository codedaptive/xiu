use super::move_ting_answers_tests::{answers, source};
use super::header_lines;
use std::collections::HashSet;
use ting::ImportLine;

#[test]
fn headers_keep_source_spelling_and_check_bindings() {
    let symbol = source();
    let mut a = answers(&symbol);
    let import = ImportLine { line: 1, text: "use crate::a::x as y;".into(),
        names: vec!["x as y".into()], from: Some("crate::a".into()) };
    a.imports.insert("a.rs".into(), vec![import.clone()]);
    let source = ["use crate::a::x as y; // note"];
    let words = HashSet::from(["y"]);
    assert!(header_lines(&a, &source, &source, &words).unwrap().is_empty());
    assert!(header_lines(&a, &source, &[], &HashSet::from(["yy"])).unwrap().is_empty());
    a.modules.get_mut("b.rs").unwrap().crate_name = Some("other".into());
    assert_eq!(header_lines(&a, &source, &[], &words).unwrap(), ["use lib::a::x as y; // note"]);
    a.imports.insert("b.rs".into(), vec![import]);
    let refusal = header_lines(&a, &source, &[], &words).unwrap_err();
    assert!(refusal.reason.unwrap().contains("b.rs:1"));
}
