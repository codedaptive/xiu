// Why an import writer answered no edits. A refusal changes nothing.

/// The reason an import writer refused; nothing in any file was changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImportRefusal {
    /// The file's language has no import writer.
    UnsupportedLanguage { language: String },
    /// The import at 1-based line `line` has a form the writer cannot rewrite safely.
    UnsafeForm { line: usize, form: &'static str },
    /// A refusal of the move itself, with no import line to name: `form` says what the writer cannot rewrite.
    UnsafeMove { form: &'static str },
}
