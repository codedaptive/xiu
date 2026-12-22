use super::{DefinitionLines, InlineFile, InlineVerdict};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InlineRequest {
    pub name: String,
    pub language: String,
    pub verdict: InlineVerdict,
    pub definition_path: String,
    pub files: Vec<InlineFile>,
    pub delete: Option<DefinitionLines>,
    pub definition_source: String,
}
