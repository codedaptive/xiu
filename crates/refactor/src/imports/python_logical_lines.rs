use crate::language::Language;
use crate::line_comment_start::line_comment_start;

pub(crate) fn python_logical_lines(text: &str) -> Vec<String> {
    let mut lines = Vec::new();
    let mut logical = String::new();
    let mut physical = text.split('\n').peekable();
    while let Some(line) = physical.next() {
        let line = line.strip_suffix('\r').unwrap_or(line);
        let code = &line[..line_comment_start(line, Language::Python).unwrap_or(line.len())];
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
