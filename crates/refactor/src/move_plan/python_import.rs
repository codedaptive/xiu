pub(crate) fn python_import(text: &str) -> bool {
    crate::imports::python_from_rest(text).is_some()
        || text.strip_prefix("import").is_some_and(|rest| rest.starts_with(char::is_whitespace))
}
