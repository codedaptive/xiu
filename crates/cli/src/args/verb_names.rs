use super::Verb;

impl Verb {
    /// Every command, in help order.
    pub const ALL: [Verb; 9] = [
        Verb::Edit,
        Verb::EditFile,
        Verb::Write,
        Verb::Rename,
        Verb::Move,
        Verb::Inline,
        Verb::Delete,
        Verb::Batch,
        Verb::Undo,
    ];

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
        }
    }

    /// The command's MCP tool name.
    pub fn mcp_name(self) -> &'static str {
        match self {
            Verb::Edit => "xiu_edit",
            Verb::EditFile => "xiu_edit_file",
            Verb::Write => "xiu_write",
            Verb::Rename => "xiu_rename",
            Verb::Move => "xiu_move",
            Verb::Inline => "xiu_inline",
            Verb::Delete => "xiu_delete",
            Verb::Batch => "xiu_batch",
            Verb::Undo => "xiu_undo",
        }
    }

    /// The command with this command-line word, if any.
    pub fn from_cli_name(name: &str) -> Option<Verb> {
        Verb::ALL.into_iter().find(|verb| verb.cli_name() == name)
    }

    /// The command with this MCP tool name, if any.
    pub fn from_mcp_name(name: &str) -> Option<Verb> {
        Verb::ALL.into_iter().find(|verb| verb.mcp_name() == name)
    }
}
