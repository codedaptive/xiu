use std::fmt;

/// Why the symbol-edit planner refused. Each prints as the one-sentence `reason` of a refused answer. The variants
/// stay distinct so the caller maps them: a text mismatch is a refusal, while the two span variants mean Ting's
/// answer is stale for the file on disk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SymbolRefusal {
    OldSourceNotFound,
    SpanOutsideText,
    SpanMismatch,
}

impl fmt::Display for SymbolRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SymbolRefusal::OldSourceNotFound => write!(f, "old_source does not match the symbol's text in the file."),
            SymbolRefusal::SpanOutsideText => write!(
                f,
                "the symbol's span from Ting lies outside the file's text; the file may have changed since Ting \
                 read it."
            ),
            SymbolRefusal::SpanMismatch => write!(
                f,
                "the symbol's span from Ting does not start on the line Ting gave; the file may have changed since \
                 Ting read it."
            ),
        }
    }
}
