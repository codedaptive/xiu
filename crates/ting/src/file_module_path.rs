// One file's module path, as C1 `module-path` gives it.
use crate::file_hash::FileHash;

#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Deserialize)]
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
