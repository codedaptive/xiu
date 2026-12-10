use super::Verb;

impl Verb {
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
            Verb::Stats => "xiu_stats",
        }
    }
}
