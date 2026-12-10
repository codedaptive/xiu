// A Python `from m import ...` as the Python writer reads it.

use super::import_name::ImportName;

/// One Python `from` import, read by `parse_python_from`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PythonFrom {
    /// The module after `from`, leading dots of a relative import included.
    pub(crate) module: String,
    /// The names it imports, each with its alias and the file line it sits on.
    pub(crate) names: Vec<ImportName>,
    /// Whether the names sit in parentheses.
    pub(crate) parenthesized: bool,
    /// The number of file lines the import spans.
    pub(crate) lines: usize,
    /// A one-line import's trailing comment with the space before it (`  # noqa`), kept when the line is rewritten.
    pub(crate) comment: Option<String>,
}
