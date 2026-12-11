use super::TargetRefusal;
use super::plan_target_file_tests::{Row, rust};

pub(super) fn rows() -> Vec<Row> {
    vec![
        Row {
            name: "lib module declarations",
            parent_lines: &["//! doc", "", "mod a;", "mod b;", "", "pub use a::A;"],
            expected: rust(4, "mod receipt;"),
            ..Row::default()
        },
        Row {
            name: "attribute on preceding line",
            parent_lines: &["mod a;", "#[cfg(test)]", "mod a_tests;", "pub fn f() {}"],
            expected: rust(3, "mod receipt;"),
            ..Row::default()
        },
        Row {
            name: "same-line attribute",
            parent_lines: &["mod a;", "#[cfg(test)] mod a_tests;", "pub fn f() {}"],
            expected: rust(2, "mod receipt;"),
            ..Row::default()
        },
        Row {
            name: "inline block is not a file module",
            parent_lines: &["mod a;", "mod inner {", "    mod deep;", "}"],
            expected: rust(1, "mod receipt;"),
            ..Row::default()
        },
        Row {
            name: "public and crate-visible modules",
            parent_lines: &["pub mod a;", "pub(crate) mod b;", "fn f() {}"],
            expected: rust(2, "mod receipt;"),
            ..Row::default()
        },
        Row {
            name: "no module after inner header",
            parent_lines: &["//! doc", "#![deny(x)]", "", "fn f() {}"],
            expected: rust(2, "mod receipt;"),
            ..Row::default()
        },
        Row {
            name: "no module or inner header",
            parent_lines: &["fn f() {}"],
            expected: rust(0, "mod receipt;"),
            ..Row::default()
        },
        Row {
            name: "file module clash",
            parent_lines: &["//! doc", "", "mod receipt;"],
            expected: Err(TargetRefusal::ModClash { line: 3, name: "receipt".into() }),
            ..Row::default()
        },
        Row {
            name: "public inline module clash",
            parent_lines: &["pub mod receipt {", "}"],
            expected: Err(TargetRefusal::ModClash { line: 1, name: "receipt".into() }),
            ..Row::default()
        },
        Row {
            name: "longer module name is not a clash",
            parent_lines: &["mod receipt_tests;"],
            expected: rust(1, "mod receipt;"),
            ..Row::default()
        },
        Row {
            name: "brace inside string does not change depth",
            parent_lines: &["const S: &str = \"{\";", "mod a;"],
            expected: rust(2, "mod receipt;"),
            ..Row::default()
        },
        Row {
            name: "quote char literals do not change depth",
            parent_lines: &[
                "fn q(c: char) -> u8 { if c == '\"' { 1 } else { 0 } }",
                "fn e() -> char { '\\\"' }",
                "mod receipt;",
            ],
            expected: Err(TargetRefusal::ModClash { line: 3, name: "receipt".into() }),
            ..Row::default()
        },
    ]
}
