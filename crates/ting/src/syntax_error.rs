// One syntax error from Ting's A3 `parse-check`.

/// One syntax error A3 `parse-check` found. `line` and `col` are as ccting gives them: the installed ccting gives
/// lines from 1 and col 0 for the first column.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct SyntaxError {
    pub line: u32,
    pub col: u32,
    pub message: String,
}
