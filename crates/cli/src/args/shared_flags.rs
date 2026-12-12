/// The flags every Code Chi tool takes before the command.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SharedFlags {
    /// `--help` or `-h`: print the help.
    pub help: bool,
    /// `--describe`: print the one-line description.
    pub describe: bool,
    /// `--version`: print the version.
    pub version: bool,
    /// `--json`: answer in JSON.
    pub json: bool,
    /// `--quiet` or `-q`: no warnings.
    pub quiet: bool,
    /// `--repo <path>`: the repository to work in.
    pub repo: Option<String>,
}
