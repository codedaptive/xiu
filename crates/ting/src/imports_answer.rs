// Ting's answer to C2 `imports`.
use crate::file_imports::FileImports;

/// Ting's answer to `imports` (C2): the file's import lines, a stale index, a file Ting gives no imports for, or a
/// language Ting does not support.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImportsAnswer {
    /// The file's imports; a file Ting does not parse, or a Rust or Python file not on disk, is found with no imports.
    Found(FileImports),
    /// The file on disk changed since Ting indexed it, past Ting's time bound. Ting gives only the file and its disk
    /// `hash` then, no imports; the caller refuses to act on it.
    Stale { file: String, hash: Option<String> },
    /// Ting gives no imports for the file (a path outside the repo, or no readable regular file); `hash` is None when
    /// Ting sends none; `message` is Ting's `not_found` text.
    NotFound { file: String, hash: Option<String>, message: String },
    /// Ting has no import rules for the file's language (such as Go); `reason` is its `unsupported` text.
    Unsupported { reason: String },
}
