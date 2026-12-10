/// The switches in `~/.config/ccxiu/config.toml`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SavingsConfig {
    /// Whether a counted text answer carries the tokens-saved line; `tokens_saved` stays in JSON either way.
    pub savings_line: bool,
    /// Whether anything is recorded: false reads no keys, writes no log line and so counts nothing.
    pub state: bool,
}

/// A missing file, or a missing key, leaves its switch on.
impl Default for SavingsConfig {
    fn default() -> Self {
        SavingsConfig { savings_line: true, state: true }
    }
}
