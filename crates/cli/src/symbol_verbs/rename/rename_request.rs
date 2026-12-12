#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenameRequest {
    pub symbol: String,
    pub new_name: String,
    pub dry_run: bool,
}
