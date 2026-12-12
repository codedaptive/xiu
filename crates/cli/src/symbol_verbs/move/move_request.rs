#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoveRequest {
    pub symbol: String,
    pub target_path: String,
    pub dry_run: bool,
}
