// tests for import_edits.rs

use crate::{ImportEdit, ImportLine, ImportRefusal, ModulePath, import_edits};

// One row: language, item, old module, new module, the one import at line 3 (text, from), expected answer.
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
    let rows: [Row; 5] = [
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
        unsupported("go"),
        unsupported("swift"),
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
            &imports,
            &["", "", text],
        );
        assert_eq!(answer, expected, "language {language:?}");
    }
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
