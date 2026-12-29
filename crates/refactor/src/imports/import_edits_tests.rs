// codechi:test zit

use crate::{ImportEdit, ImportRefusal, ModuleCrates, ModulePath, import_edits};
use ting::ImportLine;

type Row = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    Result<Vec<ImportEdit>, ImportRefusal>,
);

#[test]
fn import_edits_rows() {
    let rows: [Row; 8] = [
        (
            "rust",
            "receipt",
            "crate::old",
            "crate::new",
            "use crate::old::receipt;",
            "crate::old",
            Ok(vec![ImportEdit::Replace {
                line: 3,
                text: "use crate::new::receipt;".to_string(),
            }]),
        ),
        (
            "python",
            "receipt",
            "pkg.old",
            "pkg.new",
            "from pkg.old import receipt",
            "pkg.old",
            Ok(vec![ImportEdit::Replace {
                line: 3,
                text: "from pkg.new import receipt".to_string(),
            }]),
        ),
        (
            "go",
            "h",
            "example.com/m/util",
            "example.com/m/other",
            "import h \"example.com/m/util\"",
            "example.com/m/util",
            Ok(vec![ImportEdit::Replace {
                line: 3,
                text: "import h \"example.com/m/other\"".to_string(),
            }]),
        ),
        (
            "swift",
            "receipt",
            "Core",
            "Tools",
            "@testable import struct Core.receipt",
            "Core",
            Ok(vec![ImportEdit::Replace {
                line: 3,
                text: "@testable import struct Tools.receipt".to_string(),
            }]),
        ),
        (
            "swift",
            "receipt",
            "Core",
            "Tools",
            "import struct Other.receipt",
            "Other",
            Ok(vec![ImportEdit::InsertAfter {
                line: 3,
                text: "import Tools".to_string(),
            }]),
        ),
        unsupported("typescript"),
        unsupported("java"),
        unsupported("Rust"),
    ];
    for (language, item, old, new, text, from, expected) in rows {
        let imports = [ImportLine {
            line: 3,
            text: text.to_string(),
            names: vec![item.to_string()],
            from: Some(from.to_string()),
        }];
        let answer = import_edits(
            language,
            item,
            &ModulePath(old.to_string()),
            &ModulePath(new.to_string()),
            &ModuleCrates::default(),
            &imports,
            &["", "", text],
        );
        assert_eq!(answer, expected, "language {language:?}");
    }
}

#[test]
fn import_edits_passes_crates_to_rust() {
    let imports = [ImportLine {
        line: 1,
        text: "use my_lib::old::receipt;".to_string(),
        names: vec!["receipt".to_string()],
        from: Some("my_lib::old".to_string()),
    }];
    let crates = ModuleCrates {
        old_module: Some("my_lib".to_string()),
        new_module: Some("my_lib".to_string()),
        file: Some("my_app".to_string()),
    };
    let answer = import_edits(
        "rust",
        "receipt",
        &ModulePath("crate::old".to_string()),
        &ModulePath("crate::new".to_string()),
        &crates,
        &imports,
        &["use my_lib::old::receipt;"],
    );
    assert_eq!(answer, Ok(vec![ImportEdit::Replace {
        line: 1,
        text: "use my_lib::new::receipt;".to_string(),
    }]));
}

fn unsupported(language: &'static str) -> Row {
    (
        language,
        "receipt",
        "crate::old",
        "crate::new",
        "use crate::old::receipt;",
        "crate::old",
        Err(ImportRefusal::UnsupportedLanguage {
            language: language.to_string(),
        }),
    )
}
