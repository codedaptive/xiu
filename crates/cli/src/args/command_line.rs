use super::SharedFlags;

/// The command line split into the shared flags, the command word and the words after it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CommandLine {
    /// The shared flags given before the command.
    pub flags: SharedFlags,
    /// The command word; None when no command was given.
    pub verb: Option<String>,
    /// Every word after the command, untouched.
    pub rest: Vec<String>,
}
