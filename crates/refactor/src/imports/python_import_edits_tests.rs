// codechi:test zit

use super::python_import_edits;
use crate::{ImportEdit, ImportRefusal, ModulePath};
use ting::ImportLine;

const NEW: &str = "from pkg.new import receipt";
const BACKSLASH: &str = "a backslash continuation";
const SAME: &str = "a different item of the same name";
const UNREAD: &str = "an import form the writer does not read";

type Row = (
    &'static str,
    Vec<(u32, &'static str)>,
    Vec<&'static str>,
    Result<Vec<ImportEdit>, ImportRefusal>,
);

#[test]
fn python_import_edits_rows() {
    let rows: Vec<Row> = vec![
        ("add after the last import", vec![(1, "import os"), (2, "from x import y")], vec![], Ok(vec![ins(2, NEW)])),
        (
            "add after a shebang and a docstring",
            vec![],
            vec!["#!/usr/bin/env python3", "\"\"\"Receipts.", "", "More.\"\"\"", "", "x = 1"],
            Ok(vec![ins(4, NEW)]),
        ),
        (
            "sole old import replaced in place",
            vec![(1, "import os"), (3, "from pkg.old import receipt  # noqa")],
            vec![],
            Ok(vec![rep(3, "from pkg.new import receipt  # noqa")]),
        ),
        (
            "sole old import deleted when already imported",
            vec![(1, "from pkg.new import receipt"), (2, "from pkg.old import receipt")],
            vec![],
            Ok(vec![del(2)]),
        ),
        (
            "aliased old with the plain name already imported: replaced, alias kept",
            vec![(1, "from pkg.new import receipt"), (2, "from pkg.old import receipt as r")],
            vec![],
            Ok(vec![rep(2, "from pkg.new import receipt as r")]),
        ),
        (
            "plain old with only an alias already imported: replaced in place",
            vec![(1, "from pkg.new import receipt as r"), (2, "from pkg.old import receipt")],
            vec![],
            Ok(vec![rep(2, NEW)]),
        ),
        ("already imported adds nothing", vec![(1, "from pkg.new import receipt")], vec![], Ok(vec![])),
        (
            "other names kept",
            vec![(1, "from pkg.old import receipt, other\r")],
            vec![],
            Ok(vec![rep(1, "from pkg.old import other"), ins(1, NEW)]),
        ),
        (
            "alias kept, one-line parentheses kept",
            vec![(1, "from pkg.old import (other, receipt as r)  # moved")],
            vec![],
            Ok(vec![
                rep(1, "from pkg.old import (other)  # moved"),
                ins(1, "from pkg.new import receipt as r"),
            ]),
        ),
        (
            "multi-line: the name's line deleted",
            vec![(2, "from pkg.old import (\n    other,\n    # a comment\n    receipt,  # here\n)")],
            vec![],
            Ok(vec![del(5), ins(6, NEW)]),
        ),
        (
            "multi-line sole: first line replaced, rest deleted",
            vec![(1, "import os"), (2, "from pkg.old import (\n    receipt,\n)")],
            vec![],
            Ok(vec![rep(2, NEW), del(3), del(4)]),
        ),
        ("plain import untouched", vec![(1, "import pkg.old")], vec![], Ok(vec![ins(1, NEW)])),
        (
            "a from statement after a plain import on one line",
            vec![(1, "import a; from pkg.old import receipt")],
            vec![],
            refused(1, UNREAD),
        ),
        (
            "a plain import after a from statement on one line",
            vec![(1, "from pkg.old import receipt; import r")],
            vec![],
            refused(1, UNREAD),
        ),
        (
            "a from line with another statement the move does not touch",
            vec![(1, "from m import a; x = 1")],
            vec![],
            Ok(vec![ins(1, NEW)]),
        ),
        (
            "a plain import beside a statement that names the item",
            vec![(1, "import os; y = receipt")],
            vec![],
            Ok(vec![ins(1, NEW)]),
        ),
        (
            "a plain import of the item beside another statement",
            vec![(1, "import receipt; x = 1")],
            vec![],
            refused(1, SAME),
        ),
        (
            "a from-old import continued by a backslash after a plain import",
            vec![(1, "import a; \\\nfrom pkg.old import receipt")],
            vec![],
            refused(1, UNREAD),
        ),
        (
            "a from-old glob continued by a backslash after a plain import",
            vec![(1, "import a; \\\nfrom pkg.old import *")],
            vec![],
            refused(1, UNREAD),
        ),
        (
            "a from keyword continued by a backslash",
            vec![(1, "from\\\npkg.old import receipt")],
            vec![],
            refused(1, UNREAD),
        ),
        (
            "a backslash inside a comment does not continue the line",
            vec![(1, "import a  # x \\\nfrom pkg.old import *")],
            vec![],
            refused(1, UNREAD),
        ),
        (
            "a plain import of the item with a trailing semicolon",
            vec![(1, "import receipt;")],
            vec![],
            refused(1, SAME),
        ),
        (
            "a from-old glob beside another statement",
            vec![(1, "from pkg.old import *; x = 1")],
            vec![],
            refused(1, UNREAD),
        ),
        (
            "a from-old glob after another statement",
            vec![(1, "x = 1; from pkg.old import *")],
            vec![],
            refused(1, UNREAD),
        ),
        (
            "an aliased from-old import beside another statement",
            vec![(1, "from pkg.old import receipt as r; x = 1")],
            vec![],
            refused(1, UNREAD),
        ),
        (
            "dotted plain import beside old import",
            vec![(1, "import a.b"), (2, "from pkg.old import receipt")],
            vec![],
            Ok(vec![rep(2, "from pkg.new import receipt")]),
        ),
        (
            "multiple plain imports beside old import",
            vec![(1, "import a, b"), (2, "from pkg.old import receipt")],
            vec![],
            Ok(vec![rep(2, "from pkg.new import receipt")]),
        ),
        ("glob", vec![(1, "from pkg.old import *")], vec![], refused(1, "a glob import")),
        ("relative", vec![(4, "from .old import receipt")], vec![], refused(4, "a relative import")),
        ("relative with no space after from", vec![(1, "from.x import receipt")], vec![], refused(1, "a relative import")),
        ("relative dot straight before import", vec![(1, "from.import receipt")], vec![], refused(1, "a relative import")),
        ("relative spaced dot straight before import", vec![(1, "from .import receipt")], vec![], refused(1, "a relative import")),
        (
            "relative with no space naming another item as the name",
            vec![(1, "from pkg.old import receipt"), (2, "from.x import y as receipt")],
            vec![],
            refused(2, "a relative import"),
        ),
        ("future", vec![(1, "from __future__ import receipt")], vec![], refused(1, "a __future__ import")),
        (
            "name sharing a parenthesized line",
            vec![(1, "from pkg.old import (\n    other, receipt,\n)")],
            vec![],
            refused(1, "a moved name sharing a line of a multi-line import"),
        ),
        ("backslash continuation", vec![(3, "from pkg.old import other, \\\n    receipt")], vec![], refused(3, BACKSLASH)),
        (
            "a from-old glob over a backslash continuation",
            vec![(1, "from pkg.old import \\\n    *")],
            vec![],
            refused(1, BACKSLASH),
        ),
        (
            "a from-old glob over a backslash continuation after a plain import",
            vec![(1, "import a; from pkg.old import \\\n    *")],
            vec![],
            refused(1, UNREAD),
        ),
        (
            "two old imports, plain then aliased, each keeps its binding",
            vec![(1, "from pkg.old import receipt"), (2, "from pkg.old import receipt as r")],
            vec![],
            Ok(vec![rep(1, NEW), rep(2, "from pkg.new import receipt as r")]),
        ),
        (
            "two old imports, aliased then plain, each keeps its binding",
            vec![(1, "from pkg.old import receipt as r"), (2, "from pkg.old import receipt")],
            vec![],
            Ok(vec![rep(1, "from pkg.new import receipt as r"), rep(2, NEW)]),
        ),
        (
            "the item named only in a trailing comment",
            vec![(1, "from .models import Thing")],
            vec!["from .models import Thing  # receipt"],
            Ok(vec![ins(1, NEW)]),
        ),
        (
            "an unreadable import binding the old import's alias",
            vec![(1, "from pkg.old import receipt as r"), (2, "from b import x as r, \\\n    y")],
            vec![],
            refused(2, BACKSLASH),
        ),
        (
            "same name from another module",
            vec![(1, "from pkg.old import receipt"), (2, "from billing import receipt")],
            vec![],
            refused(2, "a different item of the same name"),
        ),
        (
            "another item of the new module bound to the name",
            vec![(1, "from pkg.new import other as receipt")],
            vec![],
            refused(1, "a different item of the same name"),
        ),
        ("plain import of the name", vec![(1, "import os"), (2, "import receipt")], vec![], refused(2, SAME)),
        (
            "plain import of the name beside old import",
            vec![(1, "from pkg.old import receipt"), (2, "import receipt")],
            vec![],
            refused(2, "a different item of the same name"),
        ),
        ("plain import aliased to the name", vec![(3, "import x as receipt")], vec![], refused(3, SAME)),
        ("dotted plain import aliased to the name", vec![(1, "import os, a.b as receipt")], vec![], refused(1, SAME)),
        (
            "Ting's text unindented, the file's line inside a block",
            vec![(2, "from pkg.old import receipt")],
            vec!["if TYPE_CHECKING:", "    from pkg.old import receipt"],
            refused(2, "an import inside a block"),
        ),
        (
            "trailing comment taken from the file",
            vec![(1, "from pkg.old import receipt, other")],
            vec!["from pkg.old import receipt, other  # noqa"],
            Ok(vec![rep(1, "from pkg.old import other  # noqa"), ins(1, NEW)]),
        ),
        (
            "the file's line is another import",
            vec![(1, "from pkg.old import receipt")],
            vec!["from pkg.other import receipt"],
            refused(1, "an import that does not match the file"),
        ),
    ];
    let old = ModulePath("pkg.old".to_string());
    let new = ModulePath("pkg.new".to_string());
    let failures: Vec<String> = rows
        .into_iter()
        .filter_map(|(name, imports, lines, expected)| {
            let imports: Vec<ImportLine> = imports
                .into_iter()
                .map(|(line, text)| ImportLine {
                    line,
                    text: text.to_string(),
                    names: match text {
                        "import a.b" => vec!["a.b".to_string()],
                        "import a, b" => vec!["a".to_string(), "b".to_string()],
                        "import receipt" | "from pkg.old import receipt" => vec!["receipt".to_string()],
                        _ => Vec::new(),
                    },
                    from: text.strip_prefix("from ").and_then(|s| s.split_whitespace().next()).map(str::to_string),
                })
                .collect();
            let file = file_of(&imports, &lines);
            let file: Vec<&str> = file.iter().map(String::as_str).collect();
            let answer = python_import_edits("receipt", &old, &new, &imports, &file);
            (answer != expected).then(|| format!("{name}: {answer:?} != {expected:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn python_import_edits_refuses_a_future_module_with_no_import() {
    let future = ModulePath("__future__".to_string());
    let new = ModulePath("pkg.new".to_string());
    let answer = python_import_edits("receipt", &future, &new, &[], &[]);
    assert_eq!(answer, Err(ImportRefusal::UnsafeMove { form: "a __future__ import" }));
}

fn ins(line: usize, text: &str) -> ImportEdit {
    ImportEdit::InsertAfter { line, text: text.to_string() }
}

fn rep(line: usize, text: &str) -> ImportEdit {
    ImportEdit::Replace { line, text: text.to_string() }
}

fn del(line: usize) -> ImportEdit {
    ImportEdit::Delete { line }
}

fn refused(line: usize, form: &'static str) -> Result<Vec<ImportEdit>, ImportRefusal> {
    Err(ImportRefusal::UnsafeForm { line, form })
}

fn file_of(imports: &[ImportLine], lines: &[&str]) -> Vec<String> {
    let mut file: Vec<String> = lines.iter().map(|line| line.to_string()).collect();
    if !lines.is_empty() {
        return file;
    }
    for import in imports {
        for (at, text) in (usize::try_from(import.line).unwrap() - 1..).zip(import.text.split('\n')) {
            if file.len() <= at {
                file.resize(at + 1, String::new());
            }
            file[at] = text.to_string();
        }
    }
    file
}
