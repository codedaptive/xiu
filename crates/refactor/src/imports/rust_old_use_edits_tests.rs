// codechi:test zit
// Tests for rust_old_use_edits.

use super::ImportEdit;
use super::ImportLine;
use super::parse_rust_use::parse_rust_use;
use super::rust_old_use_edits::rust_old_use_edits;

// One row: its name, the old use's text, the names already bound before and after, the expected edits.
type Row = (&'static str, &'static str, Vec<String>, Vec<String>, Vec<ImportEdit>);

#[test]
fn rust_old_use_edits_rows() {
    let receipt = || vec!["receipt".to_string()];
    let insert = |text: &str| ImportEdit::InsertAfter { line: 9, text: text.to_string() };
    let replace = |text: &str| ImportEdit::Replace { line: 3, text: text.to_string() };
    let rows: Vec<Row> = vec![
        (
            "sole name replaced, comment kept",
            "use crate::old::receipt; // the till",
            vec![],
            receipt(),
            vec![replace("use crate::new::receipt; // the till")],
        ),
        (
            "group of two left without braces, new line inserted",
            "use crate::old::{receipt, ledger};",
            vec![],
            receipt(),
            vec![replace("use crate::old::ledger;"), insert("use crate::new::receipt;")],
        ),
        (
            "group of three left in braces, name already bound",
            "use crate::old::{ledger as l, receipt, till};",
            receipt(),
            receipt(),
            vec![replace("use crate::old::{ledger as l, till};")],
        ),
        (
            "alias kept though the plain name is bound",
            "use crate::old::receipt as r;",
            receipt(),
            vec!["receipt".to_string(), "r".to_string()],
            vec![replace("use crate::new::receipt as r;")],
        ),
    ];
    for (name, text, mut bound, bound_after, expected) in rows {
        let import = ImportLine { line: 3, text: text.to_string(), names: vec![], from: Some("crate::old".to_string()) };
        let parsed = parse_rust_use(&import).expect("a readable use");
        let entry = parsed.names.iter().find(|entry| entry.name == "receipt").cloned().expect("receipt named");
        let file = ["", "", text];
        let edits = rust_old_use_edits(&[(parsed, entry)], "crate::new", &mut bound, 9, &file);
        assert_eq!((edits, bound), (Ok(expected), bound_after), "row {name:?}");
    }
}
