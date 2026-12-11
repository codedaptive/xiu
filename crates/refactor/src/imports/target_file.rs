// What a move needs to create a target file that does not exist.

use super::ImportEdit;

/// What a move needs to create a target file that does not exist, by the file's language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TargetFile {
    /// The new Rust file's lines (the `use` lines given, in order, nothing else, no `//!` doc), and the one edit
    /// that declares it in its parent module file (C1's `parent`).
    Rust { lines: Vec<String>, parent_edit: ImportEdit },
    /// The new Python file's lines (the import lines given, in order), and whether an empty `__init__.py` is
    /// created in the target folder.
    Python { lines: Vec<String>, init_file: bool },
}
