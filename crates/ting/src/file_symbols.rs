// Every symbol in one file, from Ting's A2 `symbols-in`.
use crate::file_symbol::FileSymbol;

/// The symbols A2 `symbols-in` found in `file` (relative to the repository), and the hash of the file their lines
/// were read from.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct FileSymbols {
    pub file: String,
    pub hash: String,
    pub symbols: Vec<FileSymbol>,
}
