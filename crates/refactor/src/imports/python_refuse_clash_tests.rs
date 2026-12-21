// codechi:test zit
// Tests for python_refuse_clash.

use super::parse_python_from::parse_python_from;
use super::python_refuse_clash::python_refuse_clash;
use crate::{ImportLine, ImportRefusal};

// One row: name, the file's imports (line, text), the name the new line binds, the expected answer. The item is
// `receipt`, moved from `pkg.old` to `pkg.new`.
type Row = (&'static str, Vec<(usize, &'static str)>, &'static str, Result<(), ImportRefusal>);

const OLD: &str = "from pkg.old import receipt";
const ALIASED: &str = "from pkg.old import receipt as r";

#[test]
fn python_refuse_clash_rows() {
    let same = |line| Err(ImportRefusal::UnsafeForm { line, form: "a different item of the same name" });
    let rows: Vec<Row> = vec![
        ("the item itself", vec![(1, OLD), (2, "from pkg.new import receipt")], "receipt", Ok(())),
        ("another module's entry", vec![(1, OLD), (2, "from b import receipt")], "receipt", same(2)),
        ("an entry bound to the alias", vec![(1, ALIASED), (3, "from b import x as r")], "r", same(3)),
        ("a plain import's first part", vec![(4, "import os, receipt.sub")], "receipt", same(4)),
        ("a plain import's alias", vec![(1, "import x as r  # c")], "r", same(1)),
        ("a # in a string after a semicolon", vec![(1, "import a; t = (\"#\", r.x)")], "r", Ok(())),
        ("an import after a # in a string", vec![(1, "import a; x = \"#\"; import r")], "r", same(1)),
        ("a plain import after a semicolon", vec![(1, "import a; import r")], "r", same(1)),
        ("unrelated names", vec![(1, "import receipts"), (2, "from b import receipt as rc")], "receipt", Ok(())),
    ];
    for (name, imports, bound, expected) in rows {
        let imports: Vec<ImportLine> = (imports.into_iter())
            .map(|(line, text)| ImportLine {
                line,
                text: text.to_string(),
                names: vec![],
                from: text.strip_prefix("from ").and_then(|s| s.split_whitespace().next()).map(str::to_string),
            })
            .collect();
        let (plains, others): (Vec<&ImportLine>, Vec<&ImportLine>) =
            imports.iter().partition(|import| import.text.starts_with("import "));
        let read = |import| (import, parse_python_from(import).expect(name));
        let froms: Vec<_> = others.into_iter().map(read).collect();
        let answer = python_refuse_clash("receipt", ["pkg.old", "pkg.new"], bound, &froms, plains.into_iter());
        assert_eq!(answer, expected, "{name}");
    }
}
