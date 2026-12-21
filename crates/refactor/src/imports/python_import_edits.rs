use crate::has_whole_name::has_whole_name;
use crate::language::Language;
use crate::line_comment_start::line_comment_start;
use super::import_text_at::import_text_at;
use super::parse_python_from::parse_python_from;
use super::python_from::PythonFrom;
use super::python_insert_after::python_insert_after;
use super::python_old_import_edits::python_old_import_edits;
use super::python_refuse_clash::python_refuse_clash;
use super::python_statements::python_statements;
use super::sort_edits::sort_edits;
use super::{ImportEdit, ImportLine, ImportRefusal, ModulePath};

const FUTURE: &str = "__future__";

pub(crate) fn python_import_edits(
    item: &str,
    old_module: &ModulePath,
    new_module: &ModulePath,
    imports: &[ImportLine],
    file_lines: &[&str],
) -> Result<Vec<ImportEdit>, ImportRefusal> {
    let (old, new) = (old_module.0.as_str(), new_module.0.as_str());
    let imports = (imports.iter().map(|import| import_text_at(import, file_lines))).collect::<Result<Vec<_>, _>>()?;
    let read: Vec<_> = (imports.iter().filter(|i| !is_plain(i))).map(|i| (i, parse_python_from(i))).collect();
    let froms: Vec<_> = read.iter().filter_map(|(i, parsed)| Some((*i, parsed.clone().ok()?))).collect();
    let olds: Vec<(usize, &PythonFrom, usize)> = (froms.iter().filter(|(_, f)| f.module == old))
        .filter_map(|(i, f)| Some((i.line, f, f.names.iter().position(|n| n.name == item)?)))
        .collect();
    let mut binds: Vec<&str> = olds.iter().map(|(_, f, pos)| f.names[*pos].alias.as_deref().unwrap_or(item)).collect();
    if binds.is_empty() {
        binds.push(item);
    }
    refuse_touching(&[&[item], &binds[..]].concat(), old, new, &read)?;
    if old == FUTURE || new == FUTURE {
        return Err(ImportRefusal::UnsafeMove { form: "a __future__ import" });
    }
    for name in &binds {
        python_refuse_clash(item, [old, new], name, &froms, imports.iter().filter(|i| is_plain(i)))?;
    }
    let mut bound: Vec<&str> = (froms.iter().filter(|(i, f)| f.module == new && !indented(i)))
        .flat_map(|(_, f)| f.names.iter().filter(|n| n.name == item).map(|n| n.alias.as_deref().unwrap_or(item)))
        .collect();
    let last = imports.iter().filter(|i| !indented(i)).map(|i| i.line + i.text.matches('\n').count()).max();
    let insert_at = last.unwrap_or_else(|| python_insert_after(file_lines));
    let mut edits = Vec::new();
    for (line, from, pos) in &olds {
        let alias = from.names[*pos].alias.as_deref();
        let new_line = format!("from {new} import {item}{}", alias.map(|a| format!(" as {a}")).unwrap_or_default());
        let name = alias.unwrap_or(item);
        let have = bound.contains(&name);
        let (old_edits, wrote) = python_old_import_edits(*line, from, *pos, have, &new_line)?;
        edits.extend(old_edits);
        if !have && !wrote {
            edits.push(ImportEdit::InsertAfter { line: insert_at, text: new_line });
        }
        bound.push(name);
    }
    if olds.is_empty() && !bound.contains(&item) {
        edits.push(ImportEdit::InsertAfter { line: insert_at, text: format!("from {new} import {item}") });
    }
    sort_edits(&mut edits);
    Ok(edits)
}

fn refuse_touching(
    words: &[&str],
    old: &str,
    new: &str,
    read: &[(&ImportLine, Result<PythonFrom, ImportRefusal>)],
) -> Result<(), ImportRefusal> {
    for (import, parsed) in read {
        let code = import.text.split('\n')
            .map(|line| &line[..line_comment_start(line, Language::Python).unwrap_or(line.len())])
            .collect::<Vec<_>>().join("\n");
        let by_name = words.iter().any(|w| import.names.iter().any(|n| n == w) || has_whole_name(code.as_bytes(), w));
        if by_name || has_old_glob(import, parsed, old) {
            check_touching(import, parsed, old, new)?;
        }
    }
    Ok(())
}

fn has_old_glob(import: &ImportLine, parsed: &Result<PythonFrom, ImportRefusal>, old: &str) -> bool {
    let matches = |from: &PythonFrom| from.module == old && is_glob(from);
    if let Ok(from) = parsed {
        return matches(from);
    }
    let joined = import.text.split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line))
        .map(|line| line.strip_suffix('\\').unwrap_or(line))
        .collect::<Vec<_>>().join(" ");
    python_statements(&joined).into_iter().any(|statement| {
        parse_python_from(&ImportLine {
            line: import.line,
            text: statement.trim().to_owned(),
            names: vec![],
            from: None,
        }).as_ref().is_ok_and(matches)
    })
}

fn check_touching(
    import: &ImportLine,
    parsed: &Result<PythonFrom, ImportRefusal>,
    old: &str,
    new: &str,
) -> Result<(), ImportRefusal> {
    if indented(import) {
        return Err(refuse(import.line, "an import inside a block"));
    }
    let from = parsed.as_ref().map_err(Clone::clone)?;
    let form = if from.module.starts_with('.') {
        "a relative import"
    } else if [from.module.as_str(), old, new].contains(&FUTURE) {
        "a __future__ import"
    } else if from.module == old && is_glob(from) {
        "a glob import"
    } else {
        return Ok(());
    };
    Err(refuse(import.line, form))
}

fn is_plain(import: &ImportLine) -> bool {
    let mut statements = python_statements(&import.text)
        .into_iter()
        .map(|s| s.trim_start_matches(|c: char| c.is_whitespace() || c == '\\'))
        .filter(|s| !s.is_empty())
        .peekable();
    statements.peek().is_some() && !statements.any(|s| {
        s.strip_prefix("from").is_some_and(|rest| rest.starts_with(char::is_whitespace))
    })
}

fn indented(import: &ImportLine) -> bool {
    import.text.starts_with(char::is_whitespace)
}

fn is_glob(from: &PythonFrom) -> bool {
    from.names.iter().any(|n| n.name == "*")
}

fn refuse(line: usize, form: &'static str) -> ImportRefusal {
    ImportRefusal::UnsafeForm { line, form }
}
