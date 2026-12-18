pub fn moot_variable_decides(variable: Option<&str>) -> Option<bool> {
    match variable {
        Some("1") => Some(true),
        Some("0") => Some(false),
        _ => None,
    }
}
