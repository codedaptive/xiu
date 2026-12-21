use super::python_from::PythonFrom;
use super::{ImportLine, ImportRefusal};
use crate::language::Language;
use crate::lexeme::Lexeme;
use crate::lexeme_at::lexeme_at;

pub(crate) fn python_refuse_clash<'a>(
    item: &str,
    modules: [&str; 2],
    bound: &str,
    froms: &[(&'a ImportLine, PythonFrom)],
    mut plains: impl Iterator<Item = &'a ImportLine>,
) -> Result<(), ImportRefusal> {
    let other_binds = |f: &PythonFrom| {
        let is_item = |name: &str| name == item && modules.contains(&f.module.as_str());
        f.names.iter().any(|n| !is_item(&n.name) && n.alias.as_deref().unwrap_or(&n.name) == bound)
    };
    let from_clash = froms.iter().find(|(_, f)| other_binds(f)).map(|(import, _)| *import);
    let plain_clash = || plains.find(|i| plain_binds(i).any(|name| name == bound));
    match from_clash.or_else(plain_clash) {
        Some(import) => Err(ImportRefusal::UnsafeForm {
            line: import.line,
            form: "a different item of the same name",
        }),
        None => Ok(()),
    }
}

fn plain_binds(import: &ImportLine) -> impl Iterator<Item = &str> {
    statements(&import.text)
        .into_iter()
        .filter_map(|statement| statement.trim_start().strip_prefix("import"))
        .filter(|rest| rest.starts_with(char::is_whitespace))
        .flat_map(|entries| entries.split(','))
        .filter_map(|entry| match entry.split_whitespace().collect::<Vec<_>>()[..] {
            [_, "as", alias] => Some(alias),
            [path] => path.split('.').next(),
            _ => None,
        })
}

fn statements(line: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut start = 0;
    let mut at = 0;
    while at < line.len() {
        match lexeme_at(line.as_bytes(), at, Language::Python) {
            Ok(Some(Lexeme::LineComment(_))) => break,
            Ok(Some(Lexeme::Literal(end) | Lexeme::BlockComment(end))) => at = end,
            Ok(None) if line.as_bytes()[at] == b';' => {
                parts.push(&line[start..at]);
                at += 1;
                start = at;
            }
            Ok(None) => at += 1,
            Err(_) => at = line.len(),
        }
    }
    parts.push(&line[start..at]);
    parts
}
