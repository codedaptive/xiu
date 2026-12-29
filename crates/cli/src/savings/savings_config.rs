#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SavingsConfig {
    pub moot: Option<bool>,
    pub savings_line: Option<bool>,
    pub ts_allow_aliases: Option<bool>,
    pub ts_allow_reexports: Option<bool>,
    pub ts_allow_type_imports: Option<bool>,
}
