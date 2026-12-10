/// How this run answers and where it works: the shared flags with the environment applied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    /// Answer in JSON.
    pub json: bool,
    /// Print no warnings.
    pub quiet: bool,
    /// Print no colour.
    pub no_color: bool,
    /// The repository to work in, absolute.
    pub repo: std::path::PathBuf,
}
