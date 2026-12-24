#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum InlineLanguage {
    Rust,
    Python,
}

impl From<InlineLanguage> for crate::language::Language {
    fn from(language: InlineLanguage) -> Self {
        match language {
            InlineLanguage::Rust => Self::Rust,
            InlineLanguage::Python => Self::Python,
        }
    }
}
