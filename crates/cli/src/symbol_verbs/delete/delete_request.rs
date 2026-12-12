#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeleteRequest {
    pub symbol: String,
    pub cascade: refactor::CascadeMode,
    pub allow_test_callers: bool,
    pub dry_run: bool,
}
