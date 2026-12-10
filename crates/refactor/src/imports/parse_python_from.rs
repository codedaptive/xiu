// Reads one Python `from` import into its module, its names and the lines they sit on.

use super::import_name::ImportName;
use super::python_from::PythonFrom;
use super::{ImportLine, ImportRefusal};

/// Reads `import`, a Python `from m import ...` as Ting's C2 answer gives it, into a [`PythonFrom`]; a leading indent
/// is read past (the writer judges it). Reads `from m import a, b as c` on one line, with or without parentheses, and
/// a parenthesized import over several lines with comment lines inside. An import over several lines without
/// parentheses is refused as "a backslash continuation", and anything else as "an import form the writer does not
/// read", each as `UnsafeForm` at the import's line.
pub(crate) fn parse_python_from(import: &ImportLine) -> Result<PythonFrom, ImportRefusal> {
    let refuse_as = |form| ImportRefusal::UnsafeForm { line: import.line, form };
    let refuse = || refuse_as("an import form the writer does not read");
    let lines: Vec<&str> = import
        .text
        .split('\n')
        .map(|l| l.strip_suffix('\r').unwrap_or(l))
        .collect();
    let (code, comment) = split_comment(lines[0]);
    let (module, rest) = head(code.trim()).ok_or_else(refuse)?;
    let parenthesized = rest.starts_with('(');
    // An import over several lines without parentheses goes on with a backslash.
    if lines.len() > 1 && !parenthesized {
        return Err(refuse_as("a backslash continuation"));
    }
    let mut segments = vec![(import.line, rest)];
    segments.extend(
        lines[1..]
            .iter()
            .enumerate()
            .map(|(i, l)| (import.line + 1 + i, split_comment(l).0.trim())),
    );
    Ok(PythonFrom {
        module: module.to_string(),
        names: names(&segments, parenthesized).ok_or_else(refuse)?,
        parenthesized,
        lines: lines.len(),
        comment: (lines.len() == 1 && !comment.is_empty()).then(|| comment.to_string()),
    })
}

/// The line's code with its end trimmed, and the rest of the line: a `#` comment with the space before it, or "".
fn split_comment(line: &str) -> (&str, &str) {
    let code = line[..line.find('#').unwrap_or(line.len())].trim_end();
    (code, line[code.len()..].trim_end())
}

/// The module and what follows `import` in `from <module> import <rest>`.
fn head(code: &str) -> Option<(&str, &str)> {
    let rest = code.strip_prefix("from")?;
    if !rest.starts_with(char::is_whitespace) {
        return None;
    }
    let rest = rest.trim_start();
    let (module, rest) = rest.split_at(rest.find(|c: char| !(ident_char(c) || c == '.'))?);
    let rest = rest.trim_start().strip_prefix("import")?;
    if module.is_empty() || !rest.starts_with(|c: char| c.is_whitespace() || c == '(') {
        return None;
    }
    Some((module, rest.trim()))
}

/// The names in the import's segments (each a file line and its code), parentheses taken off the first and last.
fn names(segments: &[(usize, &str)], parenthesized: bool) -> Option<Vec<ImportName>> {
    let last = segments.len() - 1;
    let mut names = Vec::new();
    for (i, &(line, text)) in segments.iter().enumerate() {
        let text = if parenthesized && i == 0 { text.strip_prefix('(')? } else { text };
        let text = if parenthesized && i == last { text.strip_suffix(')')? } else { text };
        for part in text.split(',').map(str::trim).filter(|p| !p.is_empty()) {
            names.push(name(part, line)?);
        }
    }
    (!names.is_empty()).then_some(names)
}

/// One `name` or `name as alias`; `*` is read as a name so the writer can see a glob.
fn name(part: &str, line: usize) -> Option<ImportName> {
    let words: Vec<&str> = part.split_whitespace().collect();
    let (name, alias) = match words[..] {
        ["*"] => ("*", None),
        [name] if ident(name) => (name, None),
        [name, "as", alias] if ident(name) && ident(alias) => (name, Some(alias.to_string())),
        _ => return None,
    };
    Some(ImportName {
        name: name.to_string(),
        alias,
        line,
    })
}

fn ident(word: &str) -> bool {
    !word.is_empty() && word.chars().all(ident_char)
}

fn ident_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}
