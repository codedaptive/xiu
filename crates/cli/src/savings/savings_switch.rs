use super::SavingsConfig;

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
            "moot" => &mut config.moot,
            _ => return Err(format!("unknown key `{key}`")),
        };
        *switch = Some(match value.trim() {
            "true" => true,
            "false" => false,
            _ => return Err(format!("{key} must be true or false")),
        });
    }
    Ok(config)
}
