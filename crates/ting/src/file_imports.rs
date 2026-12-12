// The import lines of one file, as C2 `imports` answers them.
use crate::file_hash::FileHash;
use crate::import_line::ImportLine;

/// One file's imports (C2): the file, the SHA-256 of its bytes on disk (none when it is not on disk), and its
/// import lines. `not_indexed` is Ting's text for a file it does not parse (such as `Cargo.toml`), whose `imports`
/// is empty. `files` is Ting's per-file hash and staleness list, none when the answer has no `files` key. A stale
/// answer is never read into this type. Unknown keys are ignored.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct FileImports {
    pub file: String,
    pub hash: Option<String>,
    pub imports: Vec<ImportLine>,
    #[serde(default)]
    pub not_indexed: Option<String>,
    #[serde(default)]
    pub files: Option<Vec<FileHash>>,
}
