/// One repository's recorded estimates over the `stats` window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepoStats {
    /// The repository's folder, as the log records it.
    pub repo: String,
    /// The counted calls.
    pub calls: u64,
    /// The tokens saved, summed over those calls.
    pub tokens_saved: u64,
}
