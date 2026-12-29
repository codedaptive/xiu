use super::go_import_edits;
use super::{ImportEdit, ImportRefusal, ModulePath};
use ting::ImportLine;

const OLD: &str = "example.com/m/util";
const NEW: &str = "example.com/m/other";

fn spec(line: u32, text: &str, names: &[&str], from: &str) -> ImportLine {
    ImportLine {
        line,
        text: text.to_string(),
        names: names.iter().map(|name| name.to_string()).collect(),
        from: Some(from.to_string()),
    }
}

fn replace(line: usize, text: &str) -> ImportEdit {
    ImportEdit::Replace { line, text: text.to_string() }
}

fn insert(line: usize, text: &str) -> ImportEdit {
    ImportEdit::InsertAfter { line, text: text.to_string() }
}

#[test]
fn go_import_edits_rows() {
    let added = "import \"example.com/m/other\"";
    let rows = [
        (
            "a single import",
            "package main\n\nimport \"example.com/m/util\"\n\nfunc f() { helpers.F() }\n",
            vec![spec(3, "import \"example.com/m/util\"", &[], OLD)],
            Ok(vec![replace(3, added)]),
        ),
        (
            "a grouped import keeps its alias and comment",
            "package main\n\nimport (\n\t\"fmt\"\n\th \"example.com/m/util\" // why\n)\n",
            vec![spec(4, "\"fmt\"", &[], "fmt"), spec(5, "h \"example.com/m/util\"", &["h"], OLD)],
            Ok(vec![replace(5, "\th \"example.com/m/other\" // why")]),
        ),
        (
            "a group answered as one statement, its comment naming the path untouched",
            "package main\n\nimport (\n\t// \"example.com/m/util\"\n\t\"example.com/m/util\"\n)\n",
            vec![spec(3, "import (\n\t// \"example.com/m/util\"\n\t\"example.com/m/util\"\n)", &[], OLD)],
            Ok(vec![replace(5, "\t\"example.com/m/other\"")]),
        ),
        (
            "blank and dot aliases",
            "package main\nimport _ \"example.com/m/util\"\nimport . \"example.com/m/util\"\n",
            vec![
                spec(2, "import _ \"example.com/m/util\"", &["_"], OLD),
                spec(3, "import . \"example.com/m/util\"", &["."], OLD),
            ],
            Ok(vec![replace(2, "import _ \"example.com/m/other\""), replace(3, "import . \"example.com/m/other\"")]),
        ),
        (
            "only the exact path is the old one",
            "package main\nimport \"example.com/m/utils\"\nimport \"example.com/m/util/sub\"\n",
            vec![
                spec(2, "import \"example.com/m/utils\"", &[], "example.com/m/utils"),
                spec(3, "import \"example.com/m/util/sub\"", &[], "example.com/m/util/sub"),
            ],
            Ok(vec![insert(1, added)]),
        ),
        (
            "the new path already imported the same way",
            "package main\nimport (\n\th \"example.com/m/other\"\n\th \"example.com/m/util\"\n)\n",
            vec![
                spec(3, "h \"example.com/m/other\"", &["h"], NEW),
                spec(4, "h \"example.com/m/util\"", &["h"], OLD),
            ],
            Ok(vec![ImportEdit::Delete { line: 4 }]),
        ),
        (
            "the new path already imported under another alias",
            "package main\nimport n \"example.com/m/other\"\nimport h \"example.com/m/util\"\n",
            vec![
                spec(2, "import n \"example.com/m/other\"", &["n"], NEW),
                spec(3, "import h \"example.com/m/util\"", &["h"], OLD),
            ],
            Ok(vec![replace(3, "import h \"example.com/m/other\"")]),
        ),
        (
            "only the new path imported",
            "package main\nimport \"example.com/m/other\"\n",
            vec![spec(2, "import \"example.com/m/other\"", &[], NEW)],
            Ok(vec![]),
        ),
        (
            "a blank import of the new path binds nothing",
            "package main\nimport _ \"example.com/m/other\"\n",
            vec![spec(2, "import _ \"example.com/m/other\"", &["_"], NEW)],
            Ok(vec![insert(1, added)]),
        ),
        (
            "no import yet goes after the package clause, past comments",
            "//go:build linux\n\n/*\npackage notes\n*/\npackage helpers\n\nfunc f() { F() }\n",
            vec![],
            Ok(vec![insert(6, added)]),
        ),
        (
            "no package clause",
            "func f() {}\n",
            vec![],
            Err(ImportRefusal::UnsafeMove { form: "a Go file with no package clause" }),
        ),
        (
            "an answer that does not match the file",
            "package main\nimport \"fmt\"\n",
            vec![spec(2, "import \"example.com/m/util\"", &[], OLD)],
            Err(ImportRefusal::UnsafeForm { line: 2, form: "an import that does not match the file" }),
        ),
        (
            "a line that cannot be deleted alone",
            "package main\nimport (\"example.com/m/other\"; \"example.com/m/util\")\n",
            vec![
                spec(2, "\"example.com/m/other\"", &[], NEW),
                spec(2, "\"example.com/m/util\"", &[], OLD),
            ],
            Err(ImportRefusal::UnsafeForm { line: 2, form: "an import line shared with other code" }),
        ),
    ];
    for (row, file, imports, expected) in rows {
        let lines: Vec<&str> = file.lines().collect();
        let (old, new) = (ModulePath(OLD.to_string()), ModulePath(NEW.to_string()));
        assert_eq!(go_import_edits(&old, &new, &imports, &lines), expected, "{row}");
    }
}

#[test]
fn go_import_edits_within_one_package_changes_nothing() {
    let module = ModulePath(OLD.to_string());
    let imports = [spec(2, "import \"example.com/m/util\"", &[], OLD)];
    let lines = ["package main", "import \"example.com/m/util\""];
    assert_eq!(go_import_edits(&module, &module, &imports, &lines), Ok(vec![]));
}
