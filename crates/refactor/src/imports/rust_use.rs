// A parsed Rust use line.

use super::import_name::ImportName;

/// One single-line Rust `use`, as parse_rust_use reads it from the text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RustUse {
    /// The path the names are imported from, e.g. `crate::receipts`.
    pub(crate) module: String,
    /// The names in source order; a braced group gives several, `use a::{x};` one.
    pub(crate) names: Vec<ImportName>,
    /// The text after `;` (a trailing comment, with its leading space), or empty; a rewritten line keeps it.
    pub(crate) trailing: String,
}
