use crate::language::Language;
use crate::line_comment_start::line_comment_start;

pub(crate) fn python_insert_after(file_lines: &[&str]) -> usize {
    let mut lines = file_lines
        .iter()
        .map(|l| l.trim())
        .enumerate()
        .map(|(i, l)| (i + 1, l))
        .filter(|(_, l)| !l.is_empty());
    let mut last = 0;
    let first_statement = loop {
        match lines.next() {
            Some((n, l)) if line_comment_start(l, Language::Python) == Ok(0) => last = n,
            Some(statement) => break statement,
            None => return last,
        }
    };
    let (n, line) = first_statement;
    let Some((quote, body)) = docstring_body(line) else {
        return last;
    };
    if body.contains(quote) {
        return n;
    }
    lines.find(|(_, l)| l.contains(quote)).map_or(last, |(n, _)| n)
}

fn docstring_body(line: &str) -> Option<(&'static str, &str)> {
    let line = line.strip_prefix(['r', 'u', 'R', 'U']).unwrap_or(line);
    ["\"\"\"", "'''"]
        .into_iter()
        .find_map(|q| line.strip_prefix(q).map(|body| (q, body)))
}
