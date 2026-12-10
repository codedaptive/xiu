// One parameter of a function C3 `inline-check` finds inlinable.

/// One parameter: its name and its text as written in the signature (`x` and `x: i32`). `name` is none for a
/// parameter that binds a pattern rather than one name, such as Rust's `(a, b): (i32, i32)`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct InlineParam {
    pub name: Option<String>,
    pub text: String,
}
