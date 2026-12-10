use super::Verb;

impl Verb {
    /// Whether this build runs the command: a built command is listed in help without the "not in this build yet"
    /// note and in the MCP tool list. The symbol commands answer `unavailable` while Code Chi Ting does not answer
    /// the part they need; `stats` needs neither Ting nor a repository; `batch` and `undo` are read and checked,
    /// then answered as a usage error (exit 2).
    pub fn is_built(self) -> bool {
        match self {
            Verb::Edit
            | Verb::EditFile
            | Verb::Write
            | Verb::Rename
            | Verb::Move
            | Verb::Inline
            | Verb::Delete
            | Verb::Stats => true,
            Verb::Batch | Verb::Undo => false,
        }
    }
}
