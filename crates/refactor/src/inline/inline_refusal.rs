#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InlineRefusal {
    pub path: Option<String>,
    pub line: Option<usize>,
    pub reason: String,
}
