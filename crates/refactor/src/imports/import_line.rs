// One import in a file, as Ting's C2 answer gives it.

/// Ting's C2 answer for one import.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportLine {
    /// The 1-based number of the import's first line.
    pub line: usize,
    /// The import's whole text, its lines joined by '\n' when it spans several; a trailing '\r' on a line may be
    /// present and is ignored.
    pub text: String,
    /// The names the import brings in.
    pub names: Vec<String>,
    /// The module the import imports from.
    pub from: String,
}
