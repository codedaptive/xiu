// codechi:test rit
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

#[test]
fn glob_scope_and_partial_imports() {
    let symbol = source();
    let mut a = answers(&symbol);
    let words = HashSet::from(["max", "min"]);
    for (text, refused) in [("use super::*;", true), ("from m import *", true), ("    use super::*;", false)] {
        let glob = ImportLine { line: 1, text: text.trim_start().into(), names: vec!["*".into()], from: None };
        a.imports.insert("a.rs".into(), vec![glob]);
        let result = header_lines(&a, &[text], &[], &words);
        if refused {
            assert!(result.unwrap_err().reason.unwrap().contains("a.rs:1: a glob import"));
        } else {
            assert!(result.unwrap().is_empty());
        }
    }
    let group = "use std::cmp::{max, min};";
    let one = "use std::cmp::max; // keep";
    a.imports.insert("a.rs".into(), vec![ImportLine { line: 1, text: group.into(),
        names: vec!["max".into(), "min".into()], from: Some("std::cmp".into()) }]);
    a.imports.insert("b.rs".into(), vec![ImportLine { line: 1, text: "use std::cmp::max;".into(),
        names: vec!["max".into()], from: Some("std::cmp".into()) }]);
    let error = header_lines(&a, &[group], &[one], &words).unwrap_err();
    assert!(error.reason.unwrap().contains("a.rs:1: a name the target already imports"));
    assert!(header_lines(&a, &[group], &[one], &HashSet::from(["max"])).unwrap().is_empty());
}
