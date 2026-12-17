use crate::SymbolLinesRefusal;
use std::fmt;

impl fmt::Display for SymbolLinesRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OutsideFile { start_line, end_line, line_count } => {
                write!(f, "lines {start_line} to {end_line} are outside the file of {line_count} lines")
            }
            Self::PartedRun { line } => {
                write!(f, "line {line}: an attribute, decorator or doc line parted from the symbol")
            }
            Self::MultiLineAttribute { line } => {
                write!(f, "line {line}: the last line of an attribute or decorator over several lines")
            }
            Self::BlockComment { line } => {
                write!(f, "line {line}: a block comment over several lines or a doc block, which may hide an attribute")
            }
            Self::Unreadable { line } => write!(f, "line {line}: a literal that does not close on the line"),
            Self::Annotation { line } => write!(f, "line {line}: an annotation or attribute Xiu does not read yet"),
        }
    }
}
