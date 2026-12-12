use super::SavingsConfig;

/// The `savings_line` switch read from the text of `~/.config/ccxiu/config.toml`.
///
/// Blank lines and `#` comments are skipped; every other line is `key = value`, with an optional trailing
/// `# comment`. The one key is `savings_line`, `true` or `false`; left out, it stays None. The error says why the
/// file is ignored.
pub fn savings_switch(text: &str) -> Result<SavingsConfig, String> {
    let mut config = SavingsConfig::default();
    for (index, raw) in text.lines().enumerate() {
        let line = raw.split('#').next().unwrap_or_default().trim();
        if line.is_empty() {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            return Err(format!("line {} does not parse", index + 1));
        };
        let key = key.trim();
        if key.is_empty() || !key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') {
            return Err(format!("line {} does not parse", index + 1));
        }
        if key != "savings_line" {
            return Err(format!("unknown key `{key}`"));
        }
        config.savings_line = Some(match value.trim() {
            "true" => true,
            "false" => false,
            _ => return Err(format!("{key} must be true or false")),
        });
    }
    Ok(config)
}
