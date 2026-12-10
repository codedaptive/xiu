// One import line in a C2 `imports` answer.

/// One import: its first line (1-based), its text as written (a multi-line import keeps its newlines), the names
/// it brings in as written (`hash_map::Entry as E`), and the path it imports from. `from` is empty for a Rust
/// `use regex;`, none for a Python `import a, b`, and the path otherwise (`std::collections`, `.`).
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct ImportLine {
    pub line: u32,
    pub text: String,
    pub names: Vec<String>,
    pub from: Option<String>,
}
