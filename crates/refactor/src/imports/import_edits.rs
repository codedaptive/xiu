use super::{
    ImportEdit, ImportRefusal, ModuleCrates, ModulePath, go_import_edits, python_import_edits, rust_import_edits,
    swift_import_edits,
};
use ting::ImportLine;

pub fn import_edits(
    language: &str,
    item: &str,
    old_module: &ModulePath,
    new_module: &ModulePath,
    crates: &ModuleCrates,
    imports: &[ImportLine],
    file_lines: &[&str],
) -> Result<Vec<ImportEdit>, ImportRefusal> {
    match language {
        "rust" => rust_import_edits(item, old_module, new_module, crates, imports, file_lines),
        "python" => python_import_edits(item, old_module, new_module, imports, file_lines),
        "go" => go_import_edits(item, old_module, new_module, imports, file_lines, [None, None], &[]),
        "swift" => swift_import_edits(item, old_module, new_module, imports, file_lines, false, false),
        _ => Err(ImportRefusal::UnsupportedLanguage {
            language: language.to_string(),
        }),
    }
}
