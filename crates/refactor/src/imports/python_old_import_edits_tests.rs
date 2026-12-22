// codechi:test zit
// Tests for python_old_import_edits.

use super::parse_python_from::parse_python_from;
use super::python_old_import_edits::python_old_import_edits;
use crate::{ImportEdit, ImportLine};

const NEW: &str = "from pkg.new import receipt";

// One row: name, the import's first line, its text, whether the file already imports from the new module, the answer.
type Row = (&'static str, usize, &'static str, bool, (Vec<ImportEdit>, bool));

#[test]
fn python_old_import_edits_rows() {
    let rows: [Row; 4] = [
        (
            "sole one-line import replaced, comment kept",
            3,
            "from pkg.old import receipt  # noqa",
            false,
            (vec![rep(3, "from pkg.new import receipt  # noqa")], true),
        ),
        (
            "one line with others: rewritten without the name",
            1,
            "from pkg.old import (other, receipt)  # moved",
            false,
            (vec![rep(1, "from pkg.old import (other)  # moved")], false),
        ),
        (
            "parenthesized multi-line: the name's line deleted",
            2,
            "from pkg.old import (\n    other,\n    receipt,\n)",
            true,
            (vec![ImportEdit::Delete { line: 4 }], false),
        ),
        (
            "other names' aliases kept",
            1,
            "from pkg.old import receipt, other as o",
            false,
            (vec![rep(1, "from pkg.old import other as o")], false),
        ),
    ];
    for (name, line, text, have_new, expected) in rows {
        let import = ImportLine { line, text: text.to_string(), names: Vec::new(), from: Some("pkg.old".to_string()) };
        let from = parse_python_from(&import).expect(name);
        let pos = from.names.iter().position(|n| n.name == "receipt").expect(name);
        assert_eq!(python_old_import_edits(line, &from, pos, have_new, NEW), Ok(expected), "{name}");
    }
}

fn rep(line: usize, text: &str) -> ImportEdit {
    ImportEdit::Replace { line, text: text.to_string() }
}
