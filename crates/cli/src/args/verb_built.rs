use super::Verb;

impl Verb {
    /// Whether this build runs the command: a built command is listed in help without the "not in this build yet"
    /// note and in the MCP tool list. Every command is built: the symbol commands answer `unavailable` while Code
    /// Chi Ting does not answer the part they need; `stats` needs neither Ting nor a repository.
    pub fn is_built(self) -> bool {
        match self {
            Verb::Edit
            | Verb::EditFile
            | Verb::Write
            | Verb::Rename
            | Verb::Move
            | Verb::Inline
            | Verb::Delete
            | Verb::Batch
            | Verb::Undo
            | Verb::Stats => true,
        }
    }
}
