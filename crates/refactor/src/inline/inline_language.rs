#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum InlineLanguage {
    Rust,
    Python,
    Go,
    Swift,
    TypeScript,
}

impl InlineLanguage {
    pub(crate) fn named(name: &str) -> Option<Self> {
        use crate::language::Language;

        Some(match Language::named(name)? {
            Language::Rust => Self::Rust,
            Language::Python => Self::Python,
            Language::Go => Self::Go,
            Language::Swift => Self::Swift,
            Language::TypeScript => Self::TypeScript,
        })
    }
}
