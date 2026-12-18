use super::moot_variable_decides;

pub fn moot_switch(variable: Option<&str>, config: Option<bool>) -> bool {
    moot_variable_decides(variable).or(config).unwrap_or(false)
}
