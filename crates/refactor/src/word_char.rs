pub(crate) fn word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}
