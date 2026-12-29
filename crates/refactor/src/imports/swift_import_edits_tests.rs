// codechi:test zut
use super::swift_import_edits::swift_import_edits;
use super::{ImportEdit, ImportRefusal, ModulePath};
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
    let delete = |line| ImportEdit::Delete { line };
    let outside_with_use = (false, true);
    let outside_without_use = (false, false);
    let destination = (true, true);
    for (case, (in_destination, verified_use), lines, imports, expected) in [
        (
            "module with attribute, indentation and trailing comment",
            outside_with_use,
            vec!["  @testable import\tCore  // Core\r"],
            vec![import(1, "@testable import\tCore", None, "Core")],
            vec![insert(1)],
        ),
        (
            "whole old and destination modules remain unchanged",
            outside_with_use,
            vec!["@testable import Core", "import Tools"],
            vec![import(1, "@testable import Core", None, "Core"), import(2, "import Tools", None, "Tools")],
            vec![],
        ),
        (
            "scoped imports keep kind and attributes in source order",
            outside_with_use,
            vec!["@_exported import struct Core.X", "@_spi(Core)", "import func  Core.X;"],
            vec![
                import(2, "@_spi(Core)\nimport func  Core.X;", Some("Core"), "X"),
                import(1, "@_exported import struct Core.X", Some("Core"), "X"),
            ],
            vec![replace(1, "@_exported import struct Tools.X"), replace(3, "import func  Tools.X;")],
        ),
        (
            "only exact modules and scoped items count",
            outside_with_use,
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
            outside_with_use,
            vec!["import Tools"],
            vec![import(1, "import Tools", None, "Tools")],
            vec![],
        ),
        (
            "destination item already imported",
            outside_with_use,
            vec!["import enum Tools.X"],
            vec![import(1, "import enum Tools.X", Some("Tools"), "X")],
            vec![],
        ),
        ("first import", outside_with_use, vec!["let value = X()"], vec![], vec![insert(0)]),
        (
            "whole destination import leaves the scoped one to follow the item",
            outside_with_use,
            vec!["import Tools", "import struct Core.X"],
            vec![import(1, "import Tools", None, "Tools"), import(2, "import struct Core.X", Some("Core"), "X")],
            vec![replace(2, "import struct Tools.X")],
        ),
        (
            "equivalent scoped import removes the obsolete multiline one",
            outside_with_use,
            vec!["import struct Tools.X", "@_spi(Core)", "import struct Core.X; // old"],
            vec![
                import(1, "import struct Tools.X", Some("Tools"), "X"),
                import(2, "@_spi(Core)\nimport struct Core.X;", Some("Core"), "X"),
            ],
            vec![delete(2), delete(3)],
        ),
        (
            "destination file removes the moved item's scoped import only",
            destination,
            vec!["import class Core.Y", "import struct Core.X"],
            vec![
                import(1, "import class Core.Y", Some("Core"), "Y"),
                import(2, "import struct Core.X", Some("Core"), "X"),
            ],
            vec![delete(2)],
        ),
        (
            "destination file adds no import of its own module",
            destination,
            vec!["import Core"],
            vec![import(1, "import Core", None, "Core")],
            vec![],
        ),
        (
            "no verified use adds no import",
            outside_without_use,
            vec!["import Core"],
            vec![import(1, "import Core", None, "Core")],
            vec![],
        ),
        (
            "scoped import follows the item without a verified use",
            outside_without_use,
            vec!["import struct Core.X"],
            vec![import(1, "import struct Core.X", Some("Core"), "X")],
            vec![replace(1, "import struct Tools.X")],
        ),
    ] {
        let answer = swift_import_edits("X", &old, &new, &imports, &lines, in_destination, verified_use);
        assert_eq!(answer, Ok(expected), "{case}");
    }
    let shared = swift_import_edits(
        "X",
        &old,
        &new,
        &[import(1, "import struct Core.X", Some("Core"), "X")],
        &["import struct Core.X; import class Core.Y"],
        true,
        true,
    );
    assert!(matches!(shared, Err(ImportRefusal::UnsafeForm { line: 1, .. })), "shared line: {shared:?}");
}
