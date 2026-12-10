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
            "group with trailing comma",
            "use a::{x, y as z,};",
            read("a", vec![name("x", None), name("y", Some("z"))], ""),
        ),
        ("leading ::", "use ::a::x;", refused(unreadable)),
        ("nested braces", "use a::{b::{c}, d};", refused(unreadable)),
        ("two statements", "use a::x; use b::y;", refused(unreadable)),
        ("glob", "use a::*;", refused("a glob import")),
        ("self in group", "use a::{self, x};", refused("a group with self")),
        ("relative", "use self::a::x;", refused("a relative use")),
        ("attribute", "#[cfg(test)] use a::x;", refused("a re-export or attributed use")),
    ];
    for (row, text, expected) in rows {
        let import = ImportLine {
            line: 4,
            text: text.to_string(),
            names: Vec::new(),
            from: String::new(),
        };
        assert_eq!(parse_rust_use(&import), expected, "row {row:?}");
    }
}
