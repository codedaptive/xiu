// codechi:test zit
// tests for rust_import_edits.rs

use super::rust_import_edits;
use crate::{ImportEdit, ImportLine, ImportRefusal, ModuleCrates, ModulePath};

// One row: its name, C2's imports, the file's lines (none: each import's text at its line), the expected answer.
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
        from: Some(from.to_string()),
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

// The file a row's writer reads: the row's own lines, or, when it gives none, each import's text at its line.
fn file_of(imports: &[ImportLine], lines: &[&str]) -> Vec<String> {
    let mut file: Vec<String> = lines.iter().map(|line| line.to_string()).collect();
    if !lines.is_empty() {
        return file;
    }
    for import in imports {
        for (at, text) in (import.line - 1..).zip(import.text.split('\n')) {
            if file.len() <= at {
                file.resize(at + 1, String::new());
            }
            file[at] = text.to_string();
        }
    }
    file
}

#[test]
fn rust_import_edits_rows() {
    let new_line = "use crate::new::receipt;";
    let unreadable = "a use form the writer does not read";
    let unmatched = "an import that does not match the file";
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
            "re-export",
            vec![old(1, "pub use crate::old::receipt;", &["receipt"])],
            &[],
            refused(1, "a re-export"),
        ),
        (
            "a path in a group",
            vec![import(1, "use crate::{old::receipt, x};", &["receipt", "x"], "crate")],
            &[],
            refused(1, unreadable),
        ),
        (
            "a moved name in nested braces",
            vec![import(1, "use crate::{old::{receipt}, x};", &["receipt", "x"], "crate")],
            &[],
            refused(1, "a use with nested braces"),
        ),
        (
            "a glob of the old module in nested braces",
            vec![import(3, "use crate::{old::{*}};", &[], "crate")],
            &[],
            refused(3, "a glob import"),
        ),
        (
            "an attribute separated by a comment from a deleted use",
            vec![
                old(3, "use crate::old::receipt;", &["receipt"]),
                import(4, "use crate::x::y;", &["y"], "crate::x"),
                import(5, new_line, &["receipt"], "crate::new"),
            ],
            &[
                "#[cfg(test)]",
                "// kept for the fixture",
                "use crate::old::receipt;",
                "use crate::x::y;",
                "use crate::new::receipt;",
            ],
            refused(3, "an attribute separated from its use"),
        ),
        (
            "an attributed use of the new module",
            vec![import(2, new_line, &["receipt"], "crate::new"), old(3, "use crate::old::receipt;", &["receipt"])],
            &["#[cfg(test)]", "use crate::new::receipt;", "use crate::old::receipt;"],
            refused(2, "an attributed use of the new module"),
        ),
        (
            "an attributed use of the new module, the attribute with a trailing comment",
            vec![import(2, new_line, &["receipt"], "crate::new"), old(3, "use crate::old::receipt;", &["receipt"])],
            &["#[cfg(test)] // note", "use crate::new::receipt;", "use crate::old::receipt;"],
            refused(2, "an attributed use of the new module"),
        ),
        (
            "a block comment over several lines above a use of the new module",
            vec![import(3, new_line, &["receipt"], "crate::new"), old(4, "use crate::old::receipt;", &["receipt"])],
            &["/* a", "   b */", "use crate::new::receipt;", "use crate::old::receipt;"],
            refused(3, "a block comment over several lines above a use"),
        ),
        (
            "a deleted use's attribute with a trailing comment deleted with it",
            vec![old(2, "use crate::old::receipt;", &["receipt"]), import(3, new_line, &["receipt"], "crate::new")],
            &["#[cfg(test)] // note", "use crate::old::receipt;", "use crate::new::receipt;"],
            Ok(vec![ImportEdit::Delete { line: 1 }, ImportEdit::Delete { line: 2 }]),
        ),
        (
            "a deleted use's attribute with a trailing block comment deleted with it",
            vec![old(2, "use crate::old::receipt;", &["receipt"]), import(3, new_line, &["receipt"], "crate::new")],
            &["#[cfg(test)] /* note */", "use crate::old::receipt;", "use crate::new::receipt;"],
            Ok(vec![ImportEdit::Delete { line: 1 }, ImportEdit::Delete { line: 2 }]),
        ),
        (
            "an attribute separated by a block comment from a deleted use",
            vec![old(3, "use crate::old::receipt;", &["receipt"]), import(4, new_line, &["receipt"], "crate::new")],
            &["#[cfg(test)]", "/* note */", "use crate::old::receipt;", "use crate::new::receipt;"],
            refused(3, "an attribute separated from its use"),
        ),
        (
            "an attribute on the use's own line",
            vec![old(1, "use crate::old::receipt;", &["receipt"])],
            &["#[cfg(test)] use crate::old::receipt;"],
            refused(1, "an attributed use"),
        ),
        (
            "the item named only in a trailing comment",
            vec![import(1, "use std::io::{self, Write};", &["io", "Write"], "std::io")],
            &["use std::io::{self, Write}; // receipt printing"],
            Ok(vec![insert(1, new_line)]),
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
        (
            "Ting's text unindented, the file's line inside a block",
            vec![old(3, "use crate::old::receipt;", &["receipt"])],
            &["fn f() {}", "mod tests {", "    use crate::old::receipt;", "}"],
            refused(3, "a use inside a block"),
        ),
        (
            "a use inside mod tests is not the insert anchor",
            vec![
                import(1, "use std::fmt;", &["fmt"], "std"),
                import(6, "use crate::x::y;", &["y"], "crate::x"),
            ],
            &["use std::fmt;", "", "fn f() {}", "", "mod tests {", "    use crate::x::y;", "}"],
            Ok(vec![insert(1, new_line)]),
        ),
        (
            "a deleted use's attribute deleted with it",
            vec![import(1, new_line, &["receipt"], "crate::new"), old(3, "use crate::old::receipt;", &["receipt"])],
            &["use crate::new::receipt;", "#[cfg(test)]", "use crate::old::receipt;"],
            Ok(vec![ImportEdit::Delete { line: 2 }, ImportEdit::Delete { line: 3 }]),
        ),
        (
            "a replaced sole use keeps its attribute",
            vec![old(2, "use crate::old::receipt;", &["receipt"])],
            &["#[cfg(test)]", "use crate::old::receipt;"],
            Ok(vec![replace(2, new_line)]),
        ),
        (
            "trailing comment taken from the file",
            vec![old(1, "use crate::old::{receipt, other};", &["receipt", "other"])],
            &["use crate::old::{receipt, other}; // keep"],
            Ok(vec![replace(1, "use crate::old::other; // keep"), insert(1, new_line)]),
        ),
        (
            "attributed group",
            vec![old(2, "use crate::old::{receipt, other};", &["receipt", "other"])],
            &["#[cfg(test)]", "use crate::old::{receipt, other};"],
            refused(2, "an attributed use group"),
        ),
        (
            "attribute over several lines",
            vec![import(1, new_line, &["receipt"], "crate::new"), old(4, "use crate::old::receipt;", &["receipt"])],
            &["use crate::new::receipt;", "#[cfg(any(test,", "    feature = \"x\"))]", "use crate::old::receipt;"],
            refused(4, "an attribute over several lines"),
        ),
        (
            "a third module's import bound to the old entry's alias",
            vec![
                old(1, "use crate::old::receipt as r;", &["receipt"]),
                import(2, "use crate::third::thing as r;", &["thing"], "crate::third"),
            ],
            &[],
            refused(2, "a different item of the same name"),
        ),
        (
            "the file's line is another import",
            vec![old(2, "use crate::old::receipt;", &["receipt"])],
            &["use std::fmt;", "use crate::other::receipt;"],
            refused(2, unmatched),
        ),
        (
            "the import's line is past the file's end",
            vec![old(3, "use crate::old::receipt;", &["receipt"])],
            &["use std::fmt;", "use crate::old::receipt;"],
            refused(3, unmatched),
        ),
    ];
    let (old_module, new_module) = (ModulePath("crate::old".into()), ModulePath("crate::new".into()));
    let failures: Vec<String> = rows
        .into_iter()
        .filter_map(|(name, imports, lines, expected)| {
            let file = file_of(&imports, lines);
            let file: Vec<&str> = file.iter().map(String::as_str).collect();
            let answer =
                rust_import_edits("receipt", &old_module, &new_module, &ModuleCrates::default(), &imports, &file);
            (answer != expected).then(|| format!("row {name:?}: {answer:?} != {expected:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn rust_import_edits_across_crates() {
    let rows = vec![
        (
            "plain import",
            vec![import(1, "use my_lib::old::receipt;", &["receipt"], "my_lib::old")],
            ("crate::old", "crate::new", Some("my_lib"), Some("my_lib"), Some("my_app")),
            Ok(vec![replace(1, "use my_lib::new::receipt;")]),
        ),
        (
            "aliased import",
            vec![import(1, "use my_lib::old::receipt as r;", &["receipt"], "my_lib::old")],
            ("crate::old", "crate::new", Some("my_lib"), Some("my_lib"), Some("my_app")),
            Ok(vec![replace(1, "use my_lib::new::receipt as r;")]),
        ),
        (
            "group import",
            vec![import(1, "use my_lib::old::{receipt, ledger};", &["receipt", "ledger"], "my_lib::old")],
            ("crate::old", "crate::new", Some("my_lib"), Some("my_lib"), Some("my_app")),
            Ok(vec![replace(1, "use my_lib::old::ledger;"), insert(1, "use my_lib::new::receipt;")]),
        ),
        (
            "glob import",
            vec![import(2, "use my_lib::old::*;", &[], "my_lib::old")],
            ("crate::old", "crate::new", Some("my_lib"), Some("my_lib"), Some("my_app")),
            refused(2, "a glob import"),
        ),
        (
            "no old import",
            vec![import(1, "use std::fmt;", &["fmt"], "std")],
            ("crate::old", "crate::new", Some("my_lib"), Some("my_lib"), Some("my_app")),
            Ok(vec![insert(1, "use my_lib::new::receipt;")]),
        ),
        (
            "already imported from new module",
            vec![
                import(1, "use my_lib::new::receipt;", &["receipt"], "my_lib::new"),
                import(2, "use my_lib::old::receipt;", &["receipt"], "my_lib::old"),
            ],
            ("crate::old", "crate::new", Some("my_lib"), Some("my_lib"), Some("my_app")),
            Ok(vec![ImportEdit::Delete { line: 2 }]),
        ),
        (
            "file outside library module tree",
            vec![import(1, "use my_lib::old::receipt;", &["receipt"], "my_lib::old")],
            ("crate::old", "crate::new", Some("my_lib"), Some("my_lib"), None),
            Ok(vec![replace(1, "use my_lib::new::receipt;")]),
        ),
        (
            "file in new module crate",
            vec![import(1, "use old_lib::old::receipt;", &["receipt"], "old_lib::old")],
            ("crate::old", "crate::new", Some("old_lib"), Some("new_lib"), Some("new_lib")),
            Ok(vec![replace(1, "use crate::new::receipt;")]),
        ),
        (
            "same crate",
            vec![import(1, "use crate::old::receipt;", &["receipt"], "crate::old")],
            ("crate::old", "crate::new", Some("my_lib"), Some("my_lib"), Some("my_lib")),
            Ok(vec![replace(1, "use crate::new::receipt;")]),
        ),
        (
            "new module is crate root",
            vec![import(1, "use my_lib::old::receipt;", &["receipt"], "my_lib::old")],
            ("crate::old", "crate", Some("my_lib"), Some("my_lib"), Some("my_app")),
            Ok(vec![replace(1, "use my_lib::receipt;")]),
        ),
        (
            "unknown module crates",
            vec![import(1, "use crate::old::receipt;", &["receipt"], "crate::old")],
            ("crate::old", "crate::new", None, None, Some("my_app")),
            Ok(vec![replace(1, "use crate::new::receipt;")]),
        ),
        (
            "new module is an external path",
            vec![import(1, "use my_lib::old::receipt;", &["receipt"], "my_lib::old")],
            ("crate::old", "std::fmt", Some("my_lib"), Some("my_lib"), Some("my_app")),
            Ok(vec![replace(1, "use std::fmt::receipt;")]),
        ),
        (
            "crate prefix is not a crate segment",
            vec![import(1, "use my_lib::old::receipt;", &["receipt"], "my_lib::old")],
            ("crate::old", "crate_x::a", Some("my_lib"), Some("my_lib"), Some("my_app")),
            Ok(vec![replace(1, "use crate_x::a::receipt;")]),
        ),
        // C1 never gives a hyphen (Ting's server spec :336 answers the crate as code writes it); this row pins only
        // that the writer converts nothing. The added use is written from C1's crate, with no hyphenated use to parse.
        (
            "crate written exactly as given, no conversion",
            vec![import(1, "use std::fmt;", &["fmt"], "std")],
            ("crate::old", "crate::new", Some("my-lib"), Some("my-lib"), Some("my-app")),
            Ok(vec![insert(1, "use my-lib::new::receipt;")]),
        ),
    ];
    let failures: Vec<String> = rows
        .into_iter()
        .filter_map(|(name, imports, (old_path, new_path, old, new, file), expected)| {
            let crates = ModuleCrates {
                old_module: old.map(str::to_string),
                new_module: new.map(str::to_string),
                file: file.map(str::to_string),
            };
            let lines = file_of(&imports, &[]);
            let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
            let answer = rust_import_edits(
                "receipt",
                &ModulePath(old_path.to_string()),
                &ModulePath(new_path.to_string()),
                &crates,
                &imports,
                &lines,
            );
            (answer != expected).then(|| format!("row {name:?}: {answer:?} != {expected:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
