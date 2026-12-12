// One syntax error from Ting's A3 `parse-check`.

/// One syntax error A3 `parse-check` found. `line` is 1-based and `col` 0-based, in UTF-16 units, as ccting
/// gives them.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct SyntaxError {
    pub line: u32,
    pub col: u32,
    pub message: String,
}
