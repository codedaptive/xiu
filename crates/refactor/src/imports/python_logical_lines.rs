use super::python_code_end::python_code_end;

pub(crate) fn python_logical_lines(text: &str) -> Vec<String> {
    let mut lines = Vec::new();
    let mut logical = String::new();
    let mut physical = text.split('\n').peekable();
    while let Some(line) = physical.next() {
        let line = line.strip_suffix('\r').unwrap_or(line);
        let code = &line[..python_code_end(line)];
        if let Some(prefix) = code.strip_suffix('\\') {
            logical.push_str(prefix);
            if physical.peek().is_some() {
                logical.push(' ');
                continue;
            }
        } else {
            logical.push_str(line);
        }
        lines.push(std::mem::take(&mut logical));
    }
    lines
}
