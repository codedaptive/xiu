use super::{CallPlace, DefinitionLines};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InlineRewrite {
    pub path: String,
    pub content: Vec<u8>,
    pub lines_changed: Vec<usize>,
    pub unverified: Vec<CallPlace>,
    pub deleted_lines: Option<DefinitionLines>,
}
