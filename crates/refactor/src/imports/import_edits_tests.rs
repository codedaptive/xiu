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
            Ok(vec![]),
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

#[test]
fn import_edits_gives_go_no_package_names_or_use_evidence() {
    let unaliased = ImportLine {
        line: 2,
        text: "import \"example.com/m/util\"".to_string(),
        names: vec![],
        from: Some("example.com/m/util".to_string()),
    };
    let rows = [
        (vec![unaliased], ImportRefusal::UnsafeForm {
            line: 2,
            form: "an unaliased import without equal known package names",
        }),
        (vec![], ImportRefusal::UnsafeMove { form: "an import insertion without a verified use" }),
    ];
    for (imports, expected) in rows {
        let answer = import_edits(
            "go",
            "F",
            &ModulePath("example.com/m/util".to_string()),
            &ModulePath("example.com/m/other".to_string()),
            &ModuleCrates::default(),
            &imports,
            &["package main", "import \"example.com/m/util\""],
        );
        assert_eq!(answer, Err(expected));
    }
}

#[test]
fn import_edits_refuses_go_dot_import_without_use_evidence() {
    let lines = ["package main", "import . \"example.com/m/util\"", "func f() { F(); Keep() }"];
    let dot = ImportLine {
        line: 2, text: lines[1].into(), names: vec![".".into()], from: Some("example.com/m/util".into()),
    };
    let answer = import_edits(
        "go", "F", &ModulePath("example.com/m/util".into()), &ModulePath("example.com/m/other".into()),
        &ModuleCrates::default(), &[dot], &lines,
    );
    assert!(matches!(answer, Err(ImportRefusal::UnsafeForm { line: 2, form }) if form.contains("dot")));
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
