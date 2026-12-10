/// The switches in `~/.config/ccxiu/config.toml`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SavingsConfig {
    /// Whether a counted text answer carries the tokens-saved line; absent means the next rule in the precedence
    /// decides (see `line_switched_on`). `tokens_saved` stays in JSON and the call is recorded either way.
    pub savings_line: Option<bool>,
}
