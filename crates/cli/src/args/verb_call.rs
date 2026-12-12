use super::Verb;

/// A command with its checked arguments, as read from the command line or an MCP call.
#[derive(Debug, Clone, PartialEq)]
pub struct VerbCall {
    /// The command.
    pub verb: Verb,
    /// Whether to work the change out without writing it.
    pub dry_run: bool,
    /// The arguments by snake_case name, each checked against the command's params.
    pub args: serde_json::Map<String, serde_json::Value>,
}
