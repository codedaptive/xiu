use super::CallPlace;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InlineFile {
    pub path: String,
    pub content: Vec<u8>,
    pub calls: Vec<CallPlace>,
}
