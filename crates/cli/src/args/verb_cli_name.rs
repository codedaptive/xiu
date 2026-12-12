use super::Verb;

impl Verb {
    /// The command's word on the command line.
    pub fn cli_name(self) -> &'static str {
        match self {
            Verb::Edit => "edit",
            Verb::EditFile => "edit-file",
            Verb::Write => "write",
            Verb::Rename => "rename",
            Verb::Move => "move",
            Verb::Inline => "inline",
            Verb::Delete => "delete",
            Verb::Batch => "batch",
            Verb::Undo => "undo",
            Verb::Stats => "stats",
        }
    }
}
