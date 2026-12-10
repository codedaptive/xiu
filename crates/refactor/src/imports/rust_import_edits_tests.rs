// tests for rust_import_edits.rs

use crate::{ImportEdit, ImportLine, ImportRefusal, ModulePath, rust_import_edits};

// One row: its name, C2's imports, the file's leading lines, the expected answer.
type Row = (
    &'static str,
    Vec<ImportLine>,
    &'static [&'static str],
    Result<Vec<ImportEdit>, ImportRefusal>,
);

fn import(line: usize, text: &str, names: &[&str], from: &str) -> ImportLine {
    ImportLine {
        line,
        text: text.to_string(),
        names: names.iter().map(|name| name.to_string()).collect(),
        from: from.to_string(),
    }
}

fn old(line: usize, text: &str, names: &[&str]) -> ImportLine {
    import(line, text, names, "crate::old")
}

fn insert(line: usize, text: &str) -> ImportEdit {
    ImportEdit::InsertAfter { line, text: text.to_string() }
}

fn replace(line: usize, text: &str) -> ImportEdit {
    ImportEdit::Replace { line, text: text.to_string() }
}

fn refused(line: usize, form: &'static str) -> Result<Vec<ImportEdit>, ImportRefusal> {
    Err(ImportRefusal::UnsafeForm { line, form })
}

#[test]
fn rust_import_edits_rows() {
    let new_line = "use crate::new::receipt;";
    let unreadable = "a use form the writer does not read";
    let rows: Vec<Row> = vec![
        (
            "add after the last use",
            vec![
                import(1, "use std::fmt;", &["fmt"], "std"),
                import(2, "use crate::other::ledger;", &["ledger"], "crate::other"),
            ],
            &[],
            Ok(vec![insert(2, new_line)]),
        ),
        (
            "add after inner docs and attributes",
            vec![],
            &["//! Docs.", "#![deny(x)]", "", "fn main() {}"],
            Ok(vec![insert(2, new_line)]),
        ),
        (
            "add after a use over several lines",
            vec![import(1, "use std::{\n    fmt,\n};", &["fmt"], "std")],
            &[],
            Ok(vec![insert(3, new_line)]),
        ),
        (
            "sole old import replaced in place",
            vec![old(3, "use crate::old::receipt;\r", &["receipt"])],
            &[],
            Ok(vec![replace(3, new_line)]),
        ),
        (
            "sole old import deleted when already imported",
            vec![
                import(1, new_line, &["receipt"], "crate::new"),
                old(2, "use crate::old::receipt;", &["receipt"]),
            ],
            &[],
            Ok(vec![ImportEdit::Delete { line: 2 }]),
        ),
        (
            "aliased old import replaced in place when the plain name is already imported",
            vec![
                old(1, "use crate::old::receipt as r;", &["receipt"]),
                import(2, new_line, &["receipt"], "crate::new"),
            ],
            &[],
            Ok(vec![replace(1, "use crate::new::receipt as r;")]),
        ),
        (
            "second of two identical sole old imports deleted",
            vec![
                old(1, "use crate::old::receipt;", &["receipt"]),
                old(2, "use crate::old::receipt;", &["receipt"]),
            ],
            &[],
            Ok(vec![replace(1, new_line), ImportEdit::Delete { line: 2 }]),
        ),
        (
            "group of two left as one without braces",
            vec![old(1, "use crate::old::{receipt, ledger as l};", &["receipt", "ledger"])],
            &[],
            Ok(vec![replace(1, "use crate::old::ledger as l;"), insert(1, new_line)]),
        ),
        (
            "group of three left in braces",
            vec![
                import(1, "use std::fmt;", &["fmt"], "std"),
                old(2, "use crate::old::{ledger, receipt, till};", &["ledger", "receipt", "till"]),
            ],
            &[],
            Ok(vec![replace(2, "use crate::old::{ledger, till};"), insert(2, new_line)]),
        ),
        (
            "alias kept",
            vec![old(4, "use crate::old::receipt as r;", &["receipt"])],
            &[],
            Ok(vec![replace(4, "use crate::new::receipt as r;")]),
        ),
        (
            "trailing comment kept",
            vec![old(2, "use crate::old::receipt; // the till", &["receipt"])],
            &[],
            Ok(vec![replace(2, "use crate::new::receipt; // the till")]),
        ),
        (
            "unrelated module untouched",
            vec![
                import(1, "use crate::other::ledger;", &["ledger"], "crate::other"),
                old(2, "use crate::old::receipt;", &["receipt"]),
            ],
            &[],
            Ok(vec![replace(2, new_line)]),
        ),
        ("glob", vec![old(5, "use crate::old::*;", &[])], &[], refused(5, "a glob import")),
        (
            "self in group",
            vec![old(1, "use crate::old::{self, receipt};", &["old", "receipt"])],
            &[],
            refused(1, "a group with self"),
        ),
        (
            "over several lines",
            vec![old(1, "use crate::old::{\n    receipt,\n};", &["receipt"])],
            &[],
            refused(1, "a use over several lines"),
        ),
        (
            "relative",
            vec![import(1, "use super::old::receipt;", &["receipt"], "super::old")],
            &[],
            refused(1, "a relative use"),
        ),
        (
            "inside a block",
            vec![old(7, "    use crate::old::receipt;", &["receipt"])],
            &[],
            refused(7, "a use inside a block"),
        ),
        (
            "re-export",
            vec![old(1, "pub use crate::old::receipt;", &["receipt"])],
            &[],
            refused(1, "a re-export or attributed use"),
        ),
        (
            "nested braces",
            vec![import(1, "use crate::{old::receipt, x};", &["receipt", "x"], "crate")],
            &[],
            refused(1, unreadable),
        ),
        (
            "same name from another module",
            vec![import(6, "use crate::other::receipt;", &["receipt"], "crate::other")],
            &[],
            refused(6, "a different item of the same name"),
        ),
        (
            "another item of the new module bound to the name",
            vec![import(1, "use crate::new::other as receipt;", &["receipt"], "crate::new")],
            &[],
            refused(1, "a different item of the same name"),
        ),
        ("braced glob", vec![old(2, "use crate::old::{*};", &[])], &[], refused(2, "a glob import")),
        (
            "braced glob with another entry",
            vec![old(2, "use crate::old::{ledger, *};", &["ledger"])],
            &[],
            refused(2, "a glob import"),
        ),
        (
            "glob of the old module in its parent's braces",
            vec![import(3, "use crate::{old::*};", &[], "crate")],
            &[],
            refused(3, "a glob import"),
        ),
        (
            "glob of the old module beside another entry in its parent's braces",
            vec![import(3, "use crate::{other::ledger, old::*};", &["ledger"], "crate")],
            &[],
            refused(3, "a glob import"),
        ),
    ];
    let (old_module, new_module) = (ModulePath("crate::old".into()), ModulePath("crate::new".into()));
    let failures: Vec<String> = rows
        .into_iter()
        .filter_map(|(name, imports, leading, expected)| {
            let answer = rust_import_edits("receipt", &old_module, &new_module, &imports, leading);
            (answer != expected).then(|| format!("row {name:?}: {answer:?} != {expected:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
