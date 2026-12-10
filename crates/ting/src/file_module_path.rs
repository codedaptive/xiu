// One file's module path, as C1 `module-path` gives it.
use crate::file_hash::FileHash;

/// A file's module path in its language (`crate::deep::leaf`, `pkg.mod`), with the SHA-256 of its bytes on disk (none
/// for a path not on disk), the crate name (none for a Python file and for a file outside the library's module tree,
/// such as `src/main.rs`) and the file declaring its parent module (none at a crate root). `module_path` is none for
/// a file Ting places in no module. `files` is Ting's per-file hash and staleness list, none when the answer has no
/// `files` key. Unknown keys are ignored.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct FileModulePath {
    pub file: String,
    pub hash: Option<String>,
    pub language: String,
    pub module_path: Option<String>,
    #[serde(rename = "crate")]
    pub crate_name: Option<String>,
    pub parent: Option<String>,
    #[serde(default)]
    pub files: Option<Vec<FileHash>>,
}
