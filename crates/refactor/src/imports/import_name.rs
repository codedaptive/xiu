// One name an import brings in, shared by the Rust and Python writers' parsers.

/// One name an import brings in, its `as` alias, and the 1-based file line it sits on.
// The writers' parsers that build it are written by their own units; until they land nothing constructs it, and
// the tool check refuses the dead_code warning. Remove this allow when parse_rust_use or parse_python_from uses it.
#[allow(dead_code)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ImportName {
    pub(crate) name: String,
    pub(crate) alias: Option<String>,
    pub(crate) line: usize,
}
