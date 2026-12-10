// Why C3 `inline-check` refuses to inline a function.

/// Why Ting refuses to inline a function, one of its kinds `defer`, `spawn`, `captures`, `multi-return`,
/// `side-effect-arg` and `not-single-statement`. Ting may add kinds, so a kind this list does not name is `Other`
/// with Ting's text as given. Kinds are matched case-sensitively.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
#[serde(from = "String")]
pub enum RefusalReason {
    Defer,
    Spawn,
    Captures,
    MultiReturn,
    SideEffectArg,
    NotSingleStatement,
    Other(String),
}
