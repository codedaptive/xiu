// Ting's answer to A2 `symbols-in`.
use crate::file_symbols::FileSymbols;

/// Ting's answer to A2 `symbols-in <file>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SymbolsInAnswer {
    /// The file's symbols and hash.
    Found(FileSymbols),
    /// The file on disk changed since Ting indexed it. Ting gives only the disk `hash` then and no symbols' lines.
    Stale { hash: String },
    /// Ting has no such file; `message` is its text saying so.
    NotFound { message: String },
}
