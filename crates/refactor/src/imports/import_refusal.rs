// Why an import writer answered no edits. A refusal changes nothing.

use std::fmt;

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

impl fmt::Display for ImportRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedLanguage { language } => write!(f, "not supported for {language} yet"),
            Self::UnsafeForm { line, form } => {
                write!(f, "line {line}: {form} cannot be rewritten safely; nothing was changed")
            }
            Self::UnsafeMove { form } => write!(f, "{form} cannot be rewritten safely; nothing was changed"),
        }
    }
}
