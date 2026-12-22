use super::python_blank::python_blank;

pub(crate) fn python_statement_body(statement: &str) -> &str {
    statement.trim_start_matches(python_blank)
}
