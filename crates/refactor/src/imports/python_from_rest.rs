pub(crate) fn python_from_rest(code: &str) -> Option<&str> {
    code.strip_prefix("from")
        .filter(|rest| rest.starts_with(|c: char| c.is_whitespace() || c == '.'))
}
