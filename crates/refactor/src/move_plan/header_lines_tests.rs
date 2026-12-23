// codechi:test zut
use super::{header_lines, HeaderFacts};
use std::collections::HashSet;
use ting::ImportLine;

#[test]
fn header_lines_preserve_spelling_and_check_bindings() {
    let alias = ImportLine { line: 1, text: "use crate::a::x as y;".into(),
        names: vec!["x as y".into()], from: Some("crate::a".into()) };
    let rust_glob = ImportLine { line: 1, text: "use super::*;".into(),
        names: vec!["*".into()], from: None };
    let python_glob = ImportLine { line: 1, text: "from m import *".into(),
        names: vec!["*".into()], from: None };
    let group = ImportLine { line: 1, text: "use std::cmp::{max, min};".into(),
        names: vec!["max".into(), "min".into()], from: Some("std::cmp".into()) };
    let single = ImportLine { line: 1, text: "use std::cmp::max;".into(),
        names: vec!["max".into()], from: Some("std::cmp".into()) };
    struct Case<'a> {
        name: &'a str,
        target_crate: &'a str,
        source_imports: &'a [ImportLine],
        target_imports: &'a [ImportLine],
        source: &'a [&'a str],
        target: &'a [&'a str],
        words: &'a [&'a str],
        expected: Result<Vec<&'a str>, &'a str>,
    }
    let rows = [
        Case { name: "code before use", target_crate: "lib", source_imports: std::slice::from_ref(&alias),
            target_imports: &[], source: &["pub fn g() {use crate::a::x as y; y(); }"], target: &[], words: &["y"],
            expected: Err("a.rs:1: a use form the writer does not read") },
        Case { name: "already spelled", target_crate: "lib", source_imports: std::slice::from_ref(&alias),
            target_imports: &[], source: &["use crate::a::x as y; // note"],
            target: &["use crate::a::x as y; // note"], words: &["y"], expected: Ok(vec![]) },
        Case { name: "moved import", target_crate: "lib",
            source_imports: &[ImportLine { line: 3, ..alias.clone() }], target_imports: &[],
            source: &["", "pub fn f() {", "    use crate::a::x as y;", "    y(); }"],
            target: &[], words: &["y"], expected: Ok(vec![]) },
        Case { name: "moved myself", target_crate: "lib",
            source_imports: &[ImportLine { line: 3, text: "    use crate::myself::x;".into(),
                names: vec!["x".into()], from: Some("crate::myself".into()) }], target_imports: &[],
            source: &["", "pub fn f() {", "    use crate::myself::x;", "    x(); }"],
            target: &[], words: &["x"], expected: Ok(vec![]) },
        Case { name: "moved super", target_crate: "lib",
            source_imports: &[ImportLine { line: 3, text: "use super::a::x;".into(),
                names: vec!["x".into()], from: Some("super::a".into()) }], target_imports: &[],
            source: &["", "pub fn f() {", "    use super::a::x;", "    x(); }"],
            target: &[], words: &["x"], expected: Err("a.rs:3: relative import") },
        Case { name: "moved self", target_crate: "lib",
            source_imports: &[ImportLine { line: 3, text: "use self::a::x;".into(),
                names: vec!["x".into()], from: Some("self::a".into()) }], target_imports: &[],
            source: &["", "pub fn f() {", "    use self::a::x;", "}"],
            target: &[], words: &[], expected: Err("a.rs:3: relative import") },
        Case { name: "moved leading", target_crate: "lib",
            source_imports: &[ImportLine { line: 3, text: "use ::a::x;".into(),
                names: vec!["x".into()], from: Some("::a".into()) }], target_imports: &[],
            source: &["", "pub fn f() {", "    use ::a::x;", "    x(); }"],
            target: &[], words: &["x"], expected: Err("a.rs:3: relative import") },
        Case { name: "unused", target_crate: "lib", source_imports: std::slice::from_ref(&alias),
            target_imports: &[], source: &["use crate::a::x as y; // note"], target: &[], words: &["yy"],
            expected: Ok(vec![]) },
        Case { name: "cross crate", target_crate: "other", source_imports: std::slice::from_ref(&alias),
            target_imports: &[], source: &["use crate::a::x as y; // note"], target: &[], words: &["y"],
            expected: Ok(vec!["use lib::a::x as y; // note"]) },
        Case { name: "tab after use", target_crate: "other",
            source_imports: &[ImportLine { text: "use\tcrate::a::x as y;".into(), ..alias.clone() }],
            target_imports: &[], source: &["use\tcrate::a::x as y; // note"], target: &[], words: &["y"],
            expected: Ok(vec!["use\tlib::a::x as y; // note"]) },
        Case { name: "brace after use", target_crate: "other",
            source_imports: &[ImportLine { text: "use{crate::a::x as y};".into(), ..alias.clone() }],
            target_imports: &[], source: &["use{crate::a::x as y};"], target: &[], words: &["y"],
            expected: Ok(vec!["use{lib::a::x as y};"]) },
        Case { name: "visibility before use", target_crate: "other",
            source_imports: &[ImportLine { text: "pub(crate)use crate::a::x as y;".into(), ..alias.clone() }],
            target_imports: &[], source: &["pub(crate)use crate::a::x as y;"], target: &[], words: &["y"],
            expected: Ok(vec!["pub(crate)use lib::a::x as y;"]) },
        Case { name: "newline after use", target_crate: "other",
            source_imports: &[ImportLine { text: "use\ncrate::a::x as y;".into(), ..alias.clone() }],
            target_imports: &[], source: &["use", "crate::a::x as y;"], target: &[], words: &["y"],
            expected: Ok(vec!["use", "lib::a::x as y;"]) },
        Case { name: "spaced separator", target_crate: "other",
            source_imports: &[ImportLine { text: "use crate :: a::x as y;".into(), ..alias.clone() }],
            target_imports: &[], source: &["use crate :: a::x as y;"], target: &[], words: &["y"],
            expected: Ok(vec!["use lib :: a::x as y;"]) },
        Case { name: "indented trimmed text", target_crate: "other", source_imports: std::slice::from_ref(&alias),
            target_imports: &[], source: &["    use crate::a::x as y;"], target: &[], words: &["y"],
            expected: Ok(vec!["    use lib::a::x as y;"]) },
        Case { name: "conflicting alias", target_crate: "other", source_imports: std::slice::from_ref(&alias),
            target_imports: std::slice::from_ref(&alias), source: &["use crate::a::x as y; // note"],
            target: &[], words: &["y"], expected: Err("b.rs:1: y binds a different item of the same name") },
        Case { name: "rust glob", target_crate: "lib", source_imports: std::slice::from_ref(&rust_glob),
            target_imports: &[], source: &["use super::*;"], target: &[], words: &["max", "min"],
            expected: Err("a.rs:1: a glob import the moved text may need") },
        Case { name: "python glob", target_crate: "lib", source_imports: std::slice::from_ref(&python_glob),
            target_imports: &[], source: &["from m import *"], target: &[], words: &["max", "min"],
            expected: Err("a.rs:1: a glob import the moved text may need") },
        Case { name: "nested glob", target_crate: "lib", source_imports: std::slice::from_ref(&rust_glob),
            target_imports: &[], source: &["    use super::*;"], target: &[], words: &["max", "min"],
            expected: Ok(vec![]) },
        Case { name: "partial import", target_crate: "lib", source_imports: std::slice::from_ref(&group),
            target_imports: std::slice::from_ref(&single), source: &["use std::cmp::{max, min};"],
            target: &["use std::cmp::max; // keep"], words: &["max", "min"],
            expected: Err("a.rs:1: a name the target already imports") },
        Case { name: "already imported", target_crate: "lib", source_imports: std::slice::from_ref(&group),
            target_imports: std::slice::from_ref(&single), source: &["use std::cmp::{max, min};"],
            target: &["use std::cmp::max; // keep"], words: &["max"], expected: Ok(vec![]) },
    ];
    for row in rows {
        let facts = HeaderFacts { name: "f", source_file: "a.rs", target_file: "b.rs",
            source_crate: Some("lib"), target_crate: Some(row.target_crate),
            source_imports: row.source_imports, target_imports: row.target_imports, target_symbols: &[] };
        let words: HashSet<_> = row.words.iter().copied().collect();
        let result = header_lines(&facts, row.source, row.target, &words, 2..=4);
        assert_eq!(result.as_ref().map(|lines| lines.iter().map(String::as_str).collect::<Vec<_>>())
            .map_err(String::as_str), row.expected, "{}", row.name);
    }
}
