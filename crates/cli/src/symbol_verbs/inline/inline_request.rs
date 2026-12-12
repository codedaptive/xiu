#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InlineRequest {
    pub symbol: String,
    pub delete: bool,
    pub dry_run: bool,
}
