// The Rust import writer.

use super::{ImportEdit, ImportLine, ImportRefusal, ModulePath};

/// The Rust import writer: the line edits that make a Rust file import `item` from `new_module` instead of
/// `old_module`.
pub fn rust_import_edits(
    item: &str,
    old_module: &ModulePath,
    new_module: &ModulePath,
    imports: &[ImportLine],
    leading_lines: &[&str],
) -> Result<Vec<ImportEdit>, ImportRefusal> {
    // placeholder body; the writer is filled in by its own unit
    let _ = (item, old_module, new_module, imports, leading_lines);
    Ok(Vec::new())
}
