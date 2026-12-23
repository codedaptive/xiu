use super::import_line_number::import_line_number;
use super::import_name::ImportName;
use super::python_code_end::python_code_end;
use super::python_from::PythonFrom;
use super::python_from_rest::python_from_rest;
use super::ImportRefusal;
use ting::ImportLine;

pub(crate) fn parse_python_from(import: &ImportLine) -> Result<PythonFrom, ImportRefusal> {
    let line = import_line_number(import);
    let refuse_as = |form| ImportRefusal::UnsafeForm { line, form };
    let refuse = || refuse_as("an import form the writer does not read");
    let lines: Vec<&str> = import
        .text
        .split('\n')
        .map(|l| l.strip_suffix('\r').unwrap_or(l))
        .collect();
    let (code, comment) = split_comment(lines[0]);
    let (module, rest) = head(code.trim()).ok_or_else(refuse)?;
    let parenthesized = rest.starts_with('(');
    if lines.len() > 1 && !parenthesized {
        return Err(refuse_as("a backslash continuation"));
    }
    let mut segments = vec![(line, rest)];
    segments.extend(
        lines[1..]
            .iter()
            .enumerate()
            .map(|(i, l)| (line + 1 + i, split_comment(l).0.trim())),
    );
    Ok(PythonFrom {
        module: module.to_string(),
        names: names(&segments, parenthesized).ok_or_else(refuse)?,
        parenthesized,
        lines: lines.len(),
        comment: (lines.len() == 1 && !comment.is_empty()).then(|| comment.to_string()),
    })
}

fn split_comment(line: &str) -> (&str, &str) {
    let code = line[..python_code_end(line)].trim_end();
    (code, line[code.len()..].trim_end())
}

fn head(code: &str) -> Option<(&str, &str)> {
    let rest = python_from_rest(code)?.trim_start();
    let (word, tail) = rest.split_at(rest.find(|c: char| !(ident_char(c) || c == '.'))?);
    let (module, rest) = match word.strip_suffix("import") {
        Some(dots) if !dots.is_empty() && dots.trim_matches('.').is_empty() => (dots, tail),
        _ => (word, tail.trim_start().strip_prefix("import")?),
    };
    if module.is_empty() || !rest.starts_with(|c: char| c.is_whitespace() || c == '(') {
        return None;
    }
    Some((module, rest.trim()))
}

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
