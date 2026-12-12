use super::InlineRefusalKind;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InlineRefusal {
    pub kind: InlineRefusalKind,
    pub path: Option<String>,
    pub line: Option<usize>,
    pub reason: String,
}
