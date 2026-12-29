use super::swift_import_edits::swift_import_edits;
use super::{ImportEdit, ModulePath};
use ting::ImportLine;

fn import(line: u32, text: &str, from: Option<&str>, name: &str) -> ImportLine {
    ImportLine {
        line,
        text: text.into(),
        from: from.map(String::from),
        names: vec![name.into()],
    }
}

#[test]
fn swift_import_edits_rows() {
    let old = ModulePath("Core".into());
    let new = ModulePath("Tools".into());
    let replace = |line, text: &str| ImportEdit::Replace { line, text: text.into() };
    let insert = |line| ImportEdit::InsertAfter { line, text: "import Tools".into() };
    for (case, lines, imports, expected) in [
        (
            "module with attribute, indentation and trailing comment",
            vec!["  @testable import\tCore  // Core\r"],
            vec![import(1, "@testable import\tCore", None, "Core")],
            vec![replace(1, "  @testable import\tTools  // Core")],
        ),
        (
            "scoped imports keep kind and attributes in source order",
            vec!["@_exported import struct Core.X", "@_spi(Core)", "import func  Core.X;"],
            vec![
                import(2, "@_spi(Core)\nimport func  Core.X;", Some("Core"), "X"),
                import(1, "@_exported import struct Core.X", Some("Core"), "X"),
            ],
            vec![replace(1, "@_exported import struct Tools.X"), replace(3, "import func  Tools.X;")],
        ),
        (
            "only exact modules and scoped items count",
            vec!["import CoreKit", "import class Core.XY", "import class Tools.Y", "import class Other.X"],
            vec![
                import(1, "import CoreKit", None, "CoreKit"),
                import(2, "import class Core.XY", Some("Core"), "XY"),
                import(3, "import class Tools.Y", Some("Tools"), "Y"),
                import(4, "import class Other.X", Some("Other"), "X"),
            ],
            vec![insert(4)],
        ),
        (
            "destination module already imported",
            vec!["import Tools"],
            vec![import(1, "import Tools", None, "Tools")],
            vec![],
        ),
        (
            "destination item already imported",
            vec!["import enum Tools.X"],
            vec![import(1, "import enum Tools.X", Some("Tools"), "X")],
            vec![],
        ),
        ("first import", vec!["let value = X()"], vec![], vec![insert(0)]),
    ] {
        assert_eq!(swift_import_edits("X", &old, &new, &imports, &lines), Ok(expected), "{case}");
    }
}
