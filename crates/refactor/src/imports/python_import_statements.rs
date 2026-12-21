use super::python_logical_lines::python_logical_lines;
use super::python_statements::python_statements;

pub(crate) fn python_import_statements(text: &str) -> Vec<String> {
    python_logical_lines(text)
        .iter()
        .flat_map(|line| python_statements(line))
        .map(str::to_owned)
        .collect()
}
