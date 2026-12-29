use super::SavingsConfig;

pub fn savings_switch(text: &str) -> Result<SavingsConfig, String> {
    let mut config = SavingsConfig::default();
    for (index, raw) in text.lines().enumerate() {
        let line = raw.split('#').next().unwrap_or_default().trim();
        if line.is_empty() {
            continue;
        }
        let (key, value) = key_value(line).ok_or_else(|| format!("line {} does not parse", index + 1))?;
        let switch = switch_for(&mut config, key).ok_or_else(|| format!("unknown key `{key}`"))?;
        *switch = Some(match value.trim() {
            "true" => true,
            "false" => false,
            _ => return Err(format!("{key} must be true or false")),
        });
    }
    Ok(config)
}

fn key_value(line: &str) -> Option<(&str, &str)> {
    let (key, value) = line.split_once('=')?;
    let key = key.trim();
    (!key.is_empty() && key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-'))
        .then_some((key, value))
}

fn switch_for<'a>(config: &'a mut SavingsConfig, key: &str) -> Option<&'a mut Option<bool>> {
    match key {
        "savings_line" => Some(&mut config.savings_line),
        "moot" => Some(&mut config.moot),
        "ts_allow_aliases" => Some(&mut config.ts_allow_aliases),
        "ts_allow_reexports" => Some(&mut config.ts_allow_reexports),
        "ts_allow_type_imports" => Some(&mut config.ts_allow_type_imports),
        _ => None,
    }
}
