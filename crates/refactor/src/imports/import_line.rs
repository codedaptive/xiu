// One import in a file, as Ting's C2 answer gives it.

/// Ting's C2 answer for one import.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportLine {
    /// The 1-based number of the import's first line.
    pub line: usize,
    /// The import's text as Ting gives it: from its visibility (`pub`, `pub(crate)`) or keyword (`use`, `from`,
    /// `import`) to its end (`;` in Rust, the closing `)` of a parenthesized Python import), its lines joined by '\n'
    /// when it spans several, with no indentation, trailing comment or attribute. The writers take the indentation,
    /// the trailing comment and any attribute lines from the file's own lines at `line`.
    pub text: String,
    /// The names the import brings in.
    pub names: Vec<String>,
    /// `None` for an import with no `from` clause (a Python plain import: `import a.b`, `import a, b`); the module
    /// path as Ting gives it otherwise.
    pub from: Option<String>,
}
