// codechi:test zit
// tests for parse_python_from.rs

use super::import_name::ImportName;
use super::parse_python_from::parse_python_from;
use super::python_from::PythonFrom;
use crate::{ImportLine, ImportRefusal};

#[test]
fn parse_python_from_rows() {
    let rows: [(&str, &str, Result<PythonFrom, ImportRefusal>); 7] = [
        ("a hash inside a string on a later line", "from m import (\n    a, \"#\"\n)", Err(unread())),
        (
            "one line, alias and comment",
            "from pkg.old import a, b as c  # noqa\r",
            Ok(from("pkg.old", vec![n("a", None, 7), n("b", Some("c"), 7)], false, 1, Some("  # noqa"))),
        ),
        (
            "one line in parentheses",
            "from pkg import (a, b,)",
            Ok(from("pkg", vec![n("a", None, 7), n("b", None, 7)], true, 1, None)),
        ),
        (
            "parenthesized over several lines",
            "from .m import (  # why\n    a,\n    # note\n    b as c, d\n)",
            Ok(from(".m", vec![n("a", None, 8), n("b", Some("c"), 10), n("d", None, 10)], true, 5, None)),
        ),
        ("glob", "from m import *", Ok(from("m", vec![n("*", None, 7)], false, 1, None))),
        (
            "backslash continuation",
            "from m import a, \\\n    b",
            Err(ImportRefusal::UnsafeForm { line: 7, form: "a backslash continuation" }),
        ),
        ("not a from import", "import m", Err(unread())),
    ];
    for (name, text, expected) in rows {
        let import = ImportLine {
            line: 7,
            text: text.to_string(),
            names: Vec::new(),
            from: text.strip_prefix("from ").and_then(|s| s.split_whitespace().next()).map(str::to_string),
        };
        assert_eq!(parse_python_from(&import), expected, "{name}");
    }
}

fn from(module: &str, names: Vec<ImportName>, parenthesized: bool, lines: usize, comment: Option<&str>) -> PythonFrom {
    PythonFrom {
        module: module.to_string(),
        names,
        parenthesized,
        lines,
        comment: comment.map(str::to_string),
    }
}

fn n(name: &str, alias: Option<&str>, line: usize) -> ImportName {
    ImportName {
        name: name.to_string(),
        alias: alias.map(str::to_string),
        line,
    }
}

fn unread() -> ImportRefusal {
    ImportRefusal::UnsafeForm {
        line: 7,
        form: "an import form the writer does not read",
    }
}
