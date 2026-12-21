// The Python writer's refusal of an import that binds the moved item's name to something else.

use super::python_from::PythonFrom;
use super::{ImportLine, ImportRefusal};
use crate::language::Language;
use crate::line_comment_start::line_comment_start;

/// Refuses, as "a different item of the same name" at its line, an import that binds `bound`, the name the new line
/// binds, with an entry that is not the item: any entry of `froms` (the file's `from` imports, read) other than
/// `item` from one of `modules` (the old and the new module), or a name one of `plains` (the file's plain `import`
/// lines) binds: each entry's alias, else the first part of its dotted module path.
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
    let line = &import.text.trim_start()["import".len()..];
    let entries = &line[..line_comment_start(line, Language::Python).unwrap_or(line.len())];
    entries.split(',').filter_map(|entry| match entry.split_whitespace().collect::<Vec<_>>()[..] {
        [_, "as", alias] => Some(alias),
        [path] => path.split('.').next(),
        _ => None,
    })
}
