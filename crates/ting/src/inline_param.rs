// One parameter of a function C3 `inline-check` finds inlinable.

/// One parameter: its name and its text as written in the signature (`x` and `x: i32`).
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct InlineParam {
    pub name: String,
    pub text: String,
}
