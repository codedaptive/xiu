// Why the target writer answered no target file. A refusal changes nothing.

/// Why the target writer refused; nothing in any file was changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TargetRefusal {
    /// The target's language has no target writer.
    UnsupportedLanguage { language: String },
    /// The parent already declares `mod <name>` at 1-based line `line`.
    ModClash { line: usize, name: String },
    /// C1's `parent` is null: the target is a crate root.
    CrateRoot,
}
