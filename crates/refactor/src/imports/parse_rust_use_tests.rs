// codechi:test zit
// tests for parse_rust_use.rs

use super::import_name::ImportName;
use super::parse_rust_use::parse_rust_use;
use super::rust_use::RustUse;
use crate::{ImportLine, ImportRefusal};

fn name(name: &str, alias: Option<&str>) -> ImportName {
    ImportName {
        name: name.to_string(),
        alias: alias.map(str::to_string),
        line: 4,
    }
}

fn read(module: &str, names: Vec<ImportName>, trailing: &str) -> Result<RustUse, ImportRefusal> {
    Ok(RustUse {
        module: module.to_string(),
        names,
        trailing: trailing.to_string(),
    })
}

fn refused(form: &'static str) -> Result<RustUse, ImportRefusal> {
    Err(ImportRefusal::UnsafeForm { line: 4, form })
}

#[test]
fn parse_rust_use_rows() {
    let unreadable = "a use form the writer does not read";
    let rows = [
        (
            "plain",
            "use crate::old::receipt;",
            read("crate::old", vec![name("receipt", None)], ""),
        ),
        (
            "alias and comment",
            "use a::b::x as y; // keep\r",
            read("a::b", vec![name("x", Some("y"))], " // keep"),
        ),
        (
            "unclosed block comment",
            "use a::b; /* open",
            read("a", vec![name("b", None)], " /* open"),
        ),
        (
            "closed block comment",
            "use a::b; /* c */",
            read("a", vec![name("b", None)], " /* c */"),
        ),
        (
            "group with trailing comma",
            "use a::{x, y as z,};",
            read("a", vec![name("x", None), name("y", Some("z"))], ""),
        ),
        ("leading ::", "use ::a::x;", refused("a use with a leading ::")),
        ("nested braces", "use a::{b::{c}, d};", refused("a use with nested braces")),
        ("two statements", "use a::x; use b::y;", refused("two statements on one line")),
        ("path in a group", "use a::{b::c, d};", refused(unreadable)),
        ("glob", "use a::*;", refused("a glob import")),
        ("glob in a group", "use a::{b::*, c};", refused("a glob import")),
        ("glob in nested braces", "use a::{b::{*}};", refused("a glob import")),
        ("self in group", "use a::{self, x};", refused("a group with self")),
        ("relative", "use self::a::x;", refused("a relative use")),
    ];
    let failures: Vec<String> = rows
        .into_iter()
        .filter_map(|(row, text, expected)| {
            let import = ImportLine {
                line: 4,
                text: text.to_string(),
                names: Vec::new(),
                from: None,
            };
            let answer = parse_rust_use(&import);
            (answer != expected).then(|| format!("row {row:?}: {answer:?} != {expected:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
