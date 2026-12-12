// The import writers' language dispatch.

use super::{ImportEdit, ImportLine, ImportRefusal, ModuleCrates, ModulePath, python_import_edits, rust_import_edits};

/// The line edits that make a file import `item` from `new_module` instead of `old_module`, by the file's
/// language. The language names are C1's `<language>` argument, lower case: `rust` and `python`; any other is
/// refused. `imports` is Ting's C2 answer for the file, one that is not stale: a stale answer (Ting's `stale: true`) is
/// never given to a writer, and the caller answers it as stale. `file_lines` are every line of the file, in order (a
/// trailing '\r' is ignored): the writers read each import's text there, and the file's first lines to place a new
/// import when the file has none. `crates` are C1's crates, read by the Rust writer only.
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
        _ => Err(ImportRefusal::UnsupportedLanguage {
            language: language.to_string(),
        }),
    }
}
