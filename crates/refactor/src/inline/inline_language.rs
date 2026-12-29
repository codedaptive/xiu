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
        match name {
            "rust" => Some(Self::Rust),
            "python" => Some(Self::Python),
            "go" => Some(Self::Go),
            "swift" => Some(Self::Swift),
            "typescript" | "tsx" => Some(Self::TypeScript),
            _ => None,
        }
    }
}
