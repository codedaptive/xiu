// Ting's answer to C2 `imports`.
use crate::import_line::ImportLine;

/// Ting's answer to `imports` (C2): the file, the SHA-256 of its bytes on disk (none when it is not on disk),
/// whether Ting's index of it is behind the disk, and its import lines. `not_indexed` is Ting's text for a file it
/// does not parse (such as `Cargo.toml`), whose `imports` is empty. Unknown keys are ignored.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct ImportsAnswer {
    pub file: String,
    pub hash: Option<String>,
    pub stale: bool,
    pub imports: Vec<ImportLine>,
    #[serde(default)]
    pub not_indexed: Option<String>,
}
