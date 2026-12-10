// How a symbol is reached, in a B2 `reachable` answer.

/// How one place reaches the symbol (B2): a call, another reference, or a test.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ReachKind {
    Call,
    Reference,
    Test,
}
