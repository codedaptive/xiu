use super::ParamKind;

/// One argument a command takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Param {
    /// The argument's snake_case name (the MCP key; `--kebab-name` on the command line).
    pub name: &'static str,
    /// The kind of value it takes.
    pub kind: ParamKind,
    /// Whether the command needs it.
    pub required: bool,
    /// Whether it may be given as a bare word on the command line.
    pub positional: bool,
    /// One line saying what it is, for help and the MCP tool list.
    pub about: &'static str,
}
