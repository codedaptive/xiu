// The import writers' language dispatch.

use super::{ImportEdit, ImportLine, ImportRefusal, ModulePath, python_import_edits, rust_import_edits};

/// The line edits that make a file import `item` from `new_module` instead of `old_module`, by the file's
/// language. The language names are C1's `<language>` argument, lower case: `rust` and `python`; any other is
/// refused. `imports` is Ting's C2 answer for the file; `leading_lines` are the file's first lines, which the
/// writers read to place a new import when the file has none.
pub fn import_edits(
    language: &str,
    item: &str,
    old_module: &ModulePath,
    new_module: &ModulePath,
    imports: &[ImportLine],
    leading_lines: &[&str],
) -> Result<Vec<ImportEdit>, ImportRefusal> {
    match language {
        "rust" => rust_import_edits(item, old_module, new_module, imports, leading_lines),
        "python" => python_import_edits(item, old_module, new_module, imports, leading_lines),
        _ => Err(ImportRefusal::UnsupportedLanguage {
            language: language.to_string(),
        }),
    }
}
