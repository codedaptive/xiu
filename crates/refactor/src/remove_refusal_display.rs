// The one-line text of a RemoveRefusal.

use crate::remove_refusal::RemoveRefusal;
use std::fmt;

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
