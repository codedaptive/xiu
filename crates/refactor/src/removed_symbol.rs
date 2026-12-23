#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemovedSymbol {
    pub content: Vec<u8>,
    pub start_line: usize,
    pub end_line: usize,
    pub offset: usize,
}
