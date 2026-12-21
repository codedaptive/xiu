#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SavingsConfig {
    pub moot: Option<bool>,
    pub savings_line: Option<bool>,
}
