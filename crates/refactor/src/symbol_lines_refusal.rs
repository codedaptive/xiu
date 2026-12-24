#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SymbolLinesRefusal {
    OutsideFile { start_line: usize, end_line: usize, line_count: usize },
    PartedRun { line: usize },
    MultiLineAttribute { line: usize },
    BlockComment { line: usize },
    Unreadable { line: usize },
    Annotation { line: usize },
    OtherCode { line: usize },
}
