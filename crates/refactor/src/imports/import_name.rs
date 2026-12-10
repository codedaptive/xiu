// One name an import brings in, shared by the Rust and Python writers' parsers.

/// One name an import brings in, its `as` alias, and the 1-based file line it sits on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ImportName {
    pub(crate) name: String,
    pub(crate) alias: Option<String>,
    pub(crate) line: usize,
}
