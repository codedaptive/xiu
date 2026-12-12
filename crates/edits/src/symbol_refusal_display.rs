// The one-sentence text of a SymbolRefusal.

use crate::SymbolRefusal;
use std::fmt;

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
                "the symbol's span from Ting does not start on the line Ting gave, or its byte offsets do not fall on \
                 the file's character boundaries; the file may have changed since Ting read it."
            ),
        }
    }
}
