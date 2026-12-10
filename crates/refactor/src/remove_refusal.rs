// Why a symbol's lines were not removed. A refusal changes nothing.

use std::fmt;

/// The reason `remove_symbol_lines` refused; line numbers are 1-based and inclusive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RemoveRefusal {
    /// The range ends before it starts.
    EmptyRange { start_line: usize, end_line: usize },
    /// The range starts at line 0 or ends past the file's last line.
    OutsideFile {
        start_line: usize,
        end_line: usize,
        line_count: usize,
    },
    /// The name is not a whole identifier anywhere in the range.
    NameNotInRange {
        name: String,
        start_line: usize,
        end_line: usize,
    },
}

impl fmt::Display for RemoveRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyRange { start_line, end_line } => write!(
                f,
                "lines {start_line} to {end_line} are no range: the last line comes before the first"
            ),
            Self::OutsideFile {
                start_line,
                end_line,
                line_count,
            } => write!(
                f,
                "lines {start_line} to {end_line} are outside the file, which has {line_count} lines"
            ),
            Self::NameNotInRange {
                name,
                start_line,
                end_line,
            } => write!(f, "`{name}` is not on lines {start_line} to {end_line}"),
        }
    }
}
