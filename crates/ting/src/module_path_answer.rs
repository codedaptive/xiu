// Ting's answer to C1 `module-path`.
use crate::file_module_path::FileModulePath;

/// Ting's answer to `module-path` (C1): the file's module path, not found, or a language Ting does not support.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModulePathAnswer {
    /// The file has a module path in the language.
    Found(FileModulePath),
    /// No module path: `message` is Ting's `not_found` text. `hash` is none when the file is not on disk; a file
    /// indexed as another language keeps its hash.
    NotFound { file: String, hash: Option<String>, language: String, message: String },
    /// Ting has no module rules for the language; `reason` is its `unsupported` text.
    Unsupported { reason: String },
}
