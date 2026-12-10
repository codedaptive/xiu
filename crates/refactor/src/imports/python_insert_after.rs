// Where a new import goes in a Python file with none.

/// Where a new import goes in a Python file that has none: after the leading block of the shebang, the encoding
/// cookie and other `#` comment lines (an import above them would break a shebang or a coding line), and after a
/// module docstring: a first statement starting with `"""` or `'''`, optionally prefixed r, u, R or U, ending at the
/// line that closes it, possibly the same line. Blank lines between are skipped. `file_lines` are every line of the
/// file, in order; only their start is read. Answers the 1-based number of the block's last non-blank line, 0 when
/// there is none; a docstring not closed within `file_lines` is not counted.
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
            Some((n, l)) if l.starts_with('#') => last = n,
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

/// The quote a docstring opens with and the rest of its first line, when `line` opens one.
fn docstring_body(line: &str) -> Option<(&'static str, &str)> {
    let line = line.strip_prefix(['r', 'u', 'R', 'U']).unwrap_or(line);
    ["\"\"\"", "'''"]
        .into_iter()
        .find_map(|q| line.strip_prefix(q).map(|body| (q, body)))
}
