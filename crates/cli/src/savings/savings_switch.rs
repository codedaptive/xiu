use super::SavingsConfig;

/// The switches read from the text of `~/.config/ccxiu/config.toml`.
///
/// Blank lines and `#` comments are skipped; every other line is `key = value`, with an optional trailing
/// `# comment`. The keys are `savings_line` and `state`, each `true` or `false`; a key left out stays on. The error
/// says why the file is ignored.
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
        let switch = match key {
            "savings_line" => &mut config.savings_line,
            "state" => &mut config.state,
            _ => return Err(format!("unknown key `{key}`")),
        };
        *switch = match value.trim() {
            "true" => true,
            "false" => false,
            _ => return Err(format!("{key} must be true or false")),
        };
    }
    Ok(config)
}
