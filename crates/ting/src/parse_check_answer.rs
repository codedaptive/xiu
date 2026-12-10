// Ting's answer to A3 `parse-check`.
use crate::syntax_error::SyntaxError;

/// Ting's answer to A3 `parse-check <path>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseCheckAnswer {
    /// The content parses.
    Parses,
    /// The content does not parse; the errors Ting found, which may be empty.
    Errors(Vec<SyntaxError>),
    /// Ting has no parser for the path; `reason` is its text saying so.
    Unsupported { reason: String },
}
