// What removing one symbol's lines gives back.

/// The new content and the removed line range (1-based, both ends included).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemovedSymbol {
    /// The file's content with the symbol's lines gone; every other byte as it was.
    pub content: Vec<u8>,
    /// The first removed line, 1-based.
    pub start_line: usize,
    /// The last removed line, 1-based and included.
    pub end_line: usize,
}
