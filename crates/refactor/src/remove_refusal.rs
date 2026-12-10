// Why a symbol's lines were not removed. A refusal changes nothing.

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
