// The facts the target writer needs, given as data.

use super::{ModulePath, ReferenceSite};

/// The facts the target writer needs, all as data from the caller: Ting's C1 answers and what the caller read.
#[derive(Debug, Clone, Copy)]
pub struct TargetFacts<'a> {
    /// The new file's module path, e.g. crate::a::receipt. Rust: C1's path of the file that would declare it, plus
    /// `::<name>`. Python: C1 on the target folder's `__init__.py` or the folder.
    pub module: &'a ModulePath,
    /// Rust: the file that would declare the new module (C1 on the target folder's mod.rs, lib.rs or main.rs, or the
    /// sibling `<folder>.rs`); None at a crate root.
    pub parent: Option<&'a str>,
    /// Rust: the crate of that declaring file, from C1.
    pub crate_name: Option<&'a str>,
    /// The `use` or import lines the new file needs, in order.
    pub header_lines: &'a [String],
    /// Every line of the parent file, in order (Rust only).
    pub parent_lines: &'a [&'a str],
    /// Where the rewritten references to the moved item are (Rust only).
    pub references: &'a [ReferenceSite],
    /// Python: the target folder already has an `__init__.py`.
    pub folder_has_init: bool,
    /// Python: the target folder's sibling folders have an `__init__.py`.
    pub siblings_have_init: bool,
}
