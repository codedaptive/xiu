pub fn summary_due(moot_days_text: &str, day: &str, root_id: &str) -> bool {
    let marker = format!("{day} {root_id}");
    !moot_days_text.lines().any(|line| line == marker)
}
