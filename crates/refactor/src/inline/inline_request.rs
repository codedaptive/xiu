use ting::InlineVerdict;
use super::{DefinitionLines, InlineFile};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InlineRequest {
    pub name: String,
    pub language: String,
    pub verdict: InlineVerdict,
    pub definition_path: String,
    pub files: Vec<InlineFile>,
    pub delete: Option<DefinitionLines>,
    pub definition_source: String,
}
