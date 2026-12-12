use super::Verb;

impl Verb {
    /// The command with this MCP tool name, if any.
    pub fn from_mcp_name(name: &str) -> Option<Verb> {
        Verb::ALL.into_iter().find(|verb| verb.mcp_name() == name)
    }
}
