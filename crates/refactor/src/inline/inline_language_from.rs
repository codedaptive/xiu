use super::inline_language::InlineLanguage;

impl From<InlineLanguage> for crate::language::Language {
    fn from(language: InlineLanguage) -> Self {
        match language {
            InlineLanguage::Rust => Self::Rust,
            InlineLanguage::Python => Self::Python,
            InlineLanguage::Go => Self::Go,
            InlineLanguage::Swift => Self::Swift,
            InlineLanguage::TypeScript => Self::TypeScript,
        }
    }
}
