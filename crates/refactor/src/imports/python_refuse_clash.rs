use super::import_line_number::import_line_number;
use super::python_blank::python_blank;
use super::python_from::PythonFrom;
use super::python_import_statements::python_import_statements;
use super::python_statement_body::python_statement_body;
use super::ImportRefusal;
use ting::ImportLine;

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
    let plain_clash = || plains.find(|i| plain_binds(i, bound));
    match from_clash.or_else(plain_clash) {
        Some(import) => Err(ImportRefusal::UnsafeForm {
            line: import_line_number(import),
            form: "a different item of the same name",
        }),
        None => Ok(()),
    }
}

fn plain_binds(import: &ImportLine, bound: &str) -> bool {
    python_import_statements(&import.text)
        .iter()
        .map(|s| python_statement_body(s))
        .filter_map(|statement| statement.strip_prefix("import"))
        .filter(|rest| rest.starts_with(python_blank))
        .flat_map(|entries| entries.split(','))
        .filter_map(|entry| match entry.split(python_blank).filter(|s| !s.is_empty()).collect::<Vec<_>>()[..] {
            [_, "as", alias] => Some(alias),
            [path] => path.split('.').next(),
            _ => None,
        })
        .any(|name| name == bound)
}
