pub(crate) fn python_blank(c: char) -> bool {
    c.is_whitespace() || c == '\\'
}
