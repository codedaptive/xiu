#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InlineRefusalReason {
    Defer,
    Spawn,
    Captures,
    MultiReturn,
    SideEffectArg,
    NotSingleStatement,
    Other(String),
}
