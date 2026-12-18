#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Lexeme {
    Literal(usize),
    LineComment(usize),
    BlockComment(usize),
}
