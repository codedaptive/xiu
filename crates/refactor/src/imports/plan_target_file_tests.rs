// codechi:test zit
use super::{ImportEdit, ModulePath, ReferenceSite, TargetFacts, TargetFile, TargetRefusal, plan_target_file};

pub(super) struct Row {
    pub name: &'static str,
    pub language: &'static str,
    pub module: &'static str,
    pub parent: Option<&'static str>,
    pub parent_lines: &'static [&'static str],
    pub references: &'static [(&'static str, Option<&'static str>)],
    pub folder_has_init: bool,
    pub siblings_have_init: bool,
    pub expected: Result<TargetFile, TargetRefusal>,
}

impl Default for Row {
    fn default() -> Self {
        Self {
            name: "",
            language: "rust",
            module: "crate::receipt",
            parent: Some("src/lib.rs"),
            parent_lines: &[],
            references: &[],
            folder_has_init: false,
            siblings_have_init: false,
            expected: rust(0, "mod receipt;"),
        }
    }
}

pub(super) fn rust(line: usize, text: &str) -> Result<TargetFile, TargetRefusal> {
    Ok(TargetFile::Rust {
        lines: vec!["use crate::a;".into(), "use crate::b;".into()],
        parent_edit: ImportEdit::InsertAfter { line, text: text.into() },
    })
}

pub(super) fn python(init_file: bool) -> Result<TargetFile, TargetRefusal> {
    Ok(TargetFile::Python {
        lines: vec!["import a".into(), "from b import c".into()],
        init_file,
    })
}

#[test]
fn plan_target_file_rows() {
    let rows = [
        super::mod_visibility_tests::rows(),
        super::mod_line_place_tests::rows(),
        super::rust_target_file_tests::rows(),
        super::python_target_file_tests::rows(),
        vec![Row {
            name: "unsupported language",
            language: "go",
            expected: Err(TargetRefusal::UnsupportedLanguage { language: "go".into() }),
            ..Row::default()
        }, Row {
            name: "unsupported language typescript",
            language: "typescript",
            expected: Err(TargetRefusal::UnsupportedLanguage { language: "typescript".into() }),
            ..Row::default()
        }],
    ];
    for row in rows.into_iter().flatten() {
        let module = ModulePath(row.module.into());
        let header_lines: Vec<String> = if row.language == "python" {
            vec!["import a".into(), "from b import c".into()]
        } else {
            vec!["use crate::a;".into(), "use crate::b;".into()]
        };
        let references: Vec<ReferenceSite> = row.references.iter().map(|(file, crate_name)| ReferenceSite {
            file: (*file).into(),
            crate_name: crate_name.map(str::to_string),
        }).collect();
        let facts = TargetFacts {
            module: &module,
            parent: row.parent,
            crate_name: Some("app"),
            header_lines: &header_lines,
            parent_lines: row.parent_lines,
            references: &references,
            folder_has_init: row.folder_has_init,
            siblings_have_init: row.siblings_have_init,
        };
        assert_eq!(plan_target_file(row.language, &facts), row.expected, "{}", row.name);
    }
}
