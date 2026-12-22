// codechi:test zit
use super::TargetRefusal;
use super::mod_line_place::mod_line_place;
use super::plan_target_file_tests::{Row, rust};

#[test]
fn mod_line_place_literal_rows() {
    let clash = TargetRefusal::ModClash { line: 2, name: "receipt".into() };
    let mut failures = Vec::new();
    for (case, lines, expected) in [
        ("R1 trailing backslash", ["fn f() -> &'static str { r\"x\\\" }", "mod a;"], Ok(2)),
        ("R2 embedded quote", ["const S: &str = r#\"a\"{\"#;", "mod a;"], Ok(2)),
        ("R3 module clash", ["const S: &str = r#\"a\"{\"#;", "mod receipt;"], Err(clash)),
        ("bracket in attribute literal", ["", r#"#[doc = "]"] mod a;"#], Ok(2)),
        ("module after comment close", ["/* a", "*/ mod a;"], Ok(2)),
        ("stray close leaves no depth", ["*/", "mod a;"], Ok(2)),
        ("literal before open comment", [r#"const S: &str = "/*"; /*"#, "*/ mod a;"], Ok(2)),
        ("raw string", ["const S: &str = r\"{\";", "mod a;"], Ok(2)),
        ("char", ["fn c() -> char { '{' }", "mod a;"], Ok(2)),
        ("unterminated string", ["let s = \"abc {", "mod a;"], Ok(2)),
        ("unterminated raw string", ["const S: &str = r#\"abc {", "mod a;"], Ok(2)),
    ] {
        let actual = mod_line_place("receipt", &lines);
        if actual != expected {
            failures.push(format!("{case}: expected {expected:?}, got {actual:?}"));
        }
    }
    for (case, lines, expected) in [
        ("nested block comment", &["/* a /* b", "*/", "mod receipt;", "*/"][..], Ok(0)),
        ("comment reopened after close", &["/* a", "*/ /* b", "mod receipt;", "*/ mod a;"][..], Ok(4)),
        ("comment opened after a stray close", &["x */ y /* z", "mod receipt;", "*/ mod a;"][..], Ok(3)),
    ] {
        let actual = mod_line_place("receipt", lines);
        if actual != expected {
            failures.push(format!("{case}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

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
