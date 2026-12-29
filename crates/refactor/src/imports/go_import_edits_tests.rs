// codechi:test zut
use super::go_import_edits;
use super::{ImportEdit, ImportRefusal, ModulePath};
use ting::{ImportLine, PlaceKind, ReferencePlace};

const OLD: &str = "example.com/m/util";
const NEW: &str = "example.com/m/other";
const SAME: [Option<&str>; 2] = [Some("helpers"), Some("helpers")];
const UNKNOWN: [Option<&str>; 2] = [None, None];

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

fn unequal_names(line: usize) -> ImportRefusal {
    ImportRefusal::UnsafeForm { line, form: "an unaliased import without equal known package names" }
}

fn other_name(line: usize) -> ImportRefusal {
    ImportRefusal::UnsafeForm { line, form: "an import whose destination is already imported under another name" }
}

#[test]
fn go_import_edits_rows() {
    let added = "import \"example.com/m/other\"";
    let rows = [
        (
            "a single import",
            "package main\n\nimport \"example.com/m/util\"\n\nfunc f() { helpers.F() }\n",
            vec![spec(3, "import \"example.com/m/util\"", &[], OLD)],
            SAME,
            Some((5, 19)),
            Ok(vec![replace(3, added)]),
        ),
        (
            "a grouped import keeps its alias and comment",
            "package main\n\nimport (\n\t\"fmt\"\n\th \"example.com/m/util\" // why\n)\n",
            vec![spec(4, "\"fmt\"", &[], "fmt"), spec(5, "h \"example.com/m/util\"", &["h"], OLD)],
            SAME,
            None,
            Ok(vec![replace(5, "\th \"example.com/m/other\" // why")]),
        ),
        (
            "a group answered as one statement, its comment naming the path untouched",
            "package main\n\nimport (\n\t// \"example.com/m/util\"\n\t\"example.com/m/util\"\n)\n",
            vec![spec(3, "import (\n\t// \"example.com/m/util\"\n\t\"example.com/m/util\"\n)", &[], OLD)],
            SAME,
            None,
            Ok(vec![replace(5, "\t\"example.com/m/other\"")]),
        ),
        (
            "a blank alias",
            "package main\nimport _ \"example.com/m/util\"\n",
            vec![spec(2, "import _ \"example.com/m/util\"", &["_"], OLD)],
            SAME,
            None,
            Ok(vec![replace(2, "import _ \"example.com/m/other\"")]),
        ),
        (
            "only the exact path is the old one",
            "package main\nimport \"example.com/m/utils\"\nimport \"example.com/m/util/sub\"\nfunc f() { helpers.F() }\n",
            vec![
                spec(2, "import \"example.com/m/utils\"", &[], "example.com/m/utils"),
                spec(3, "import \"example.com/m/util/sub\"", &[], "example.com/m/util/sub"),
            ],
            SAME,
            Some((4, 19)),
            Ok(vec![insert(1, added)]),
        ),
        (
            "the new path already imported the same way",
            "package main\nimport (\n\th \"example.com/m/other\"\n\th \"example.com/m/util\"\n)\n",
            vec![
                spec(3, "h \"example.com/m/other\"", &["h"], NEW),
                spec(4, "h \"example.com/m/util\"", &["h"], OLD),
            ],
            SAME,
            None,
            Ok(vec![ImportEdit::Delete { line: 4 }]),
        ),
        (
            "the new path already imported under another alias",
            "package main\nimport n \"example.com/m/other\"\nimport h \"example.com/m/util\"\n",
            vec![
                spec(2, "import n \"example.com/m/other\"", &["n"], NEW),
                spec(3, "import h \"example.com/m/util\"", &["h"], OLD),
            ],
            SAME,
            None,
            Err(other_name(3)),
        ),
        (
            "other uses of the destination do not block a served use",
            "package main\nimport \"example.com/m/other\"\nfunc f() { helpers.F(); helpers.Keep() }\n",
            vec![spec(2, "import \"example.com/m/other\"", &[], NEW)],
            SAME,
            Some((3, 19)),
            Ok(vec![]),
        ),
        (
            "the existing destination alias supplies the binding without package names",
            "package main\nimport h \"example.com/m/other\"\nfunc f() { h.F() }\n",
            vec![spec(2, "import h \"example.com/m/other\"", &["h"], NEW)],
            UNKNOWN,
            Some((3, 13)),
            Ok(vec![]),
        ),
        (
            "a blank import of the new path is not inserted a second time",
            "package main\nimport _ \"example.com/m/other\"\nfunc f() { helpers.F() }\n",
            vec![spec(2, "import _ \"example.com/m/other\"", &["_"], NEW)],
            SAME,
            Some((3, 19)),
            Err(other_name(2)),
        ),
        (
            "no import yet goes after the package clause, past comments",
            "//go:build linux\n\n/*\npackage notes\n*/\npackage main\n\nfunc f() { helpers.F(); helpers.Keep() }\n",
            vec![],
            [None, Some("helpers")],
            Some((8, 19)),
            Ok(vec![insert(6, added)]),
        ),
        (
            "no package clause",
            "func f() { helpers.F() }\n",
            vec![],
            SAME,
            Some((1, 19)),
            Err(ImportRefusal::UnsafeMove { form: "a Go file with no package clause" }),
        ),
        (
            "an answer that does not match the file",
            "package main\nimport \"fmt\"\n",
            vec![spec(2, "import \"example.com/m/util\"", &[], OLD)],
            SAME,
            None,
            Err(ImportRefusal::UnsafeForm { line: 2, form: "an import that does not match the file" }),
        ),
        (
            "a line that cannot be deleted alone",
            "package main\nimport (\"example.com/m/other\"; \"example.com/m/util\")\n",
            vec![
                spec(2, "\"example.com/m/other\"", &[], NEW),
                spec(2, "\"example.com/m/util\"", &[], OLD),
            ],
            SAME,
            None,
            Err(ImportRefusal::UnsafeForm { line: 2, form: "an import line shared with other code" }),
        ),
        (
            "an explicit alias needs no package names",
            "package main\nimport h \"example.com/m/util\" // keep\nfunc f() { h.F() }\n",
            vec![spec(2, "import h \"example.com/m/util\"", &["h"], OLD)],
            UNKNOWN,
            Some((3, 13)),
            Ok(vec![replace(2, "import h \"example.com/m/other\" // keep")]),
        ),
        (
            "different package names",
            "package main\nimport \"example.com/m/util\"\n",
            vec![spec(2, "import \"example.com/m/util\"", &[], OLD)],
            [Some("alpha"), Some("beta")],
            None,
            Err(unequal_names(2)),
        ),
        (
            "unknown old package name",
            "package main\nimport \"example.com/m/util\"\n",
            vec![spec(2, "import \"example.com/m/util\"", &[], OLD)],
            [None, Some("helpers")],
            None,
            Err(unequal_names(2)),
        ),
        (
            "unknown destination package name",
            "package main\nimport \"example.com/m/util\"\n",
            vec![spec(2, "import \"example.com/m/util\"", &[], OLD)],
            [Some("helpers"), None],
            None,
            Err(unequal_names(2)),
        ),
        (
            "empty package names are unknown",
            "package main\nimport \"example.com/m/util\"\n",
            vec![spec(2, "import \"example.com/m/util\"", &[], OLD)],
            [Some(""), Some("")],
            None,
            Err(unequal_names(2)),
        ),
        (
            "no import and no verified use",
            "package main\nimport \"fmt\"\n",
            vec![spec(2, "import \"fmt\"", &[], "fmt")],
            SAME,
            None,
            Err(ImportRefusal::UnsafeMove { form: "an import insertion without a verified use" }),
        ),
        (
            "the destination already binds the same name through an alias",
            "package main\nimport helpers \"example.com/m/other\"\nimport \"example.com/m/util\"\n",
            vec![
                spec(2, "import helpers \"example.com/m/other\"", &["helpers"], NEW),
                spec(3, "import \"example.com/m/util\"", &[], OLD),
            ],
            SAME,
            None,
            Ok(vec![ImportEdit::Delete { line: 3 }]),
        ),
        (
            "an alias the unaliased destination does not supply",
            "package main\nimport \"example.com/m/other\"\nimport h \"example.com/m/util\"\n",
            vec![
                spec(2, "import \"example.com/m/other\"", &[], NEW),
                spec(3, "import h \"example.com/m/util\"", &["h"], OLD),
            ],
            SAME,
            None,
            Err(other_name(3)),
        ),
        (
            "a blank destination import is no rival to an alias",
            "package main\nimport _ \"example.com/m/other\"\nimport h \"example.com/m/util\"\n",
            vec![
                spec(2, "import _ \"example.com/m/other\"", &["_"], NEW),
                spec(3, "import h \"example.com/m/util\"", &["h"], OLD),
            ],
            SAME,
            None,
            Ok(vec![replace(3, "import h \"example.com/m/other\"")]),
        ),
        (
            "another use of the old package",
            "package main\nimport \"example.com/m/util\"\nfunc f() { helpers.F(); helpers.Keep() }\n",
            vec![spec(2, "import \"example.com/m/util\"", &[], OLD)],
            SAME,
            Some((3, 19)),
            Err(ImportRefusal::UnsafeForm { line: 2, form: "an import with another use of the old package" }),
        ),
    ];
    for (row, file, imports, names, position, expected) in rows {
        let lines: Vec<&str> = file.lines().collect();
        let (old, new) = (ModulePath(OLD.to_string()), ModulePath(NEW.to_string()));
        let place = position.map(|(line, col)| usage(line, col));
        let answer = go_import_edits("F", &old, &new, &imports, &lines, names, place.as_ref().as_slice());
        assert_eq!(answer, expected, "{row}");
    }
}

#[test]
fn go_import_edits_multiple_old_bindings() {
    let (old, new) = (ModulePath(OLD.into()), ModulePath(NEW.into()));
    let imports = [
        spec(2, "import a \"example.com/m/util\"", &["a"], OLD),
        spec(3, "import b \"example.com/m/util\"", &["b"], OLD),
    ];
    for (case, body, columns, expected) in [
        ("both aliases covered", "func f() { a.F(); b.F() }", vec![13, 20],
            Ok(vec![replace(2, "import a \"example.com/m/other\""),
                replace(3, "import b \"example.com/m/other\"")])),
        ("uncovered use", "func f() { a.F(); b.F(); c.F() }", vec![13, 20, 27],
            Err(ImportRefusal::UnsafeMove { form: "a bare, stale or mismatched use of the moved name" })),
        ("other old member", "func f() { a.F(); b.F(); b.Keep() }", vec![13, 20],
            Err(ImportRefusal::UnsafeForm { line: 3, form: "an import with another use of the old package" })),
    ] {
        let lines = ["package main", imports[0].text.as_str(), imports[1].text.as_str(), body];
        let places: Vec<_> = columns.into_iter().map(|col| usage(4, col)).collect();
        let uses: Vec<_> = places.iter().collect();
        assert_eq!(go_import_edits("F", &old, &new, &imports, &lines, SAME, &uses), expected, "{case}");
    }
}

fn usage(line: u32, col: u32) -> ReferencePlace {
    ReferencePlace {
        file: "client.go".into(), line, col, end_col: col + 1, kind: PlaceKind::Use, verified: true,
    }
}

#[test]
fn go_import_edits_refuse_unserved_uses() {
    let (old, new) = (ModulePath(OLD.into()), ModulePath(NEW.into()));
    let rows = [
        ("bare insertion", vec![], SAME, "func f() { F() }", 11, "bare"),
        ("missing destination name", vec![], UNKNOWN, "func f() { other.F() }", 17, "package"),
        ("old alias", vec![spec(2, "import h \"example.com/m/util\"", &["h"], OLD)],
            SAME, "func f() { F() }", 11, "bare"),
        ("destination alias", vec![spec(2, "import h \"example.com/m/other\"", &["h"], NEW)],
            SAME, "func f() { helpers.F() }", 19, "bare"),
        ("old dot", vec![spec(2, "import . \"example.com/m/util\"", &["."], OLD)],
            SAME, "func f() { F() }", 11, "dot"),
    ];
    for (row, imports, names, body, col, reason) in rows {
        let lines = ["package main", imports.first().map_or("", |import| import.text.as_str()), body];
        let error = go_import_edits("F", &old, &new, &imports, &lines, names, &[&usage(3, col)]).expect_err(row);
        assert!(error.to_string().contains(reason), "{row}: {error:?}");
    }
}

#[test]
fn go_import_edits_within_one_package_changes_nothing() {
    let module = ModulePath(OLD.to_string());
    let imports = [spec(2, "import \"example.com/m/util\"", &[], OLD)];
    let lines = ["package main", "import \"example.com/m/util\""];
    assert_eq!(go_import_edits("F", &module, &module, &imports, &lines, UNKNOWN, &[]), Ok(vec![]));
}
