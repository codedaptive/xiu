use super::go_binding_used::go_binding_used;
use super::go_package_line::go_package_line;
use super::import_line_number::import_line_number;
use super::sort_edits::sort_edits;
use super::{ImportEdit, ImportRefusal, ModulePath};
use ting::{ImportLine, ReferencePlace};

const OTHER_NAME: &str = "an import whose destination is already imported under another name";

pub(crate) fn go_import_edits(
    item: &str,
    old_module: &ModulePath,
    new_module: &ModulePath,
    imports: &[ImportLine],
    file_lines: &[&str],
    names: [Option<&str>; 2],
    uses: &[&ReferencePlace],
) -> Result<Vec<ImportEdit>, ImportRefusal> {
    if old_module == new_module {
        return Ok(Vec::new());
    }
    let (old, new) = (old_module.0.as_str(), new_module.0.as_str());
    let names = names.map(|name| name.filter(|name| !name.is_empty()));
    let news: Vec<&ImportLine> = imports.iter().filter(|import| import.from.as_deref() == Some(new)).collect();
    let mut edits = (imports.iter().filter(|import| import.from.as_deref() == Some(old)))
        .map(|import| old_import_edit(import, item, [old, new], &news, names, file_lines, uses))
        .collect::<Result<Vec<_>, _>>()?;
    if edits.is_empty() {
        return destination_edits(item, new, &news, names[1], file_lines, uses);
    }
    sort_edits(&mut edits);
    Ok(edits)
}

fn destination_edits(
    item: &str,
    new: &str,
    news: &[&ImportLine],
    package: Option<&str>,
    file_lines: &[&str],
    uses: &[&ReferencePlace],
) -> Result<Vec<ImportEdit>, ImportRefusal> {
    let existing = news.iter().map(|import| import.names.first().map(String::as_str))
        .find(|alias| *alias != Some("_"));
    let binding = match existing {
        Some(Some(".")) => return Ok(Vec::new()),
        Some(_) if uses.is_empty() => return Ok(Vec::new()),
        Some(alias) => alias.or(package),
        None if uses.is_empty() => {
            return Err(ImportRefusal::UnsafeMove { form: "an import insertion without a verified use" });
        }
        None => {
            if let Some(blank) = news.first() {
                return Err(ImportRefusal::UnsafeForm { line: import_line_number(blank), form: OTHER_NAME });
            }
            package
        }
    }.ok_or(ImportRefusal::UnsafeMove { form: "an import without a known destination package name" })?;
    go_binding_used(file_lines, binding, item, uses)?;
    if existing.is_some() {
        return Ok(Vec::new());
    }
    let line = go_package_line(file_lines)?;
    Ok(vec![ImportEdit::InsertAfter { line, text: format!("import \"{new}\"") }])
}

fn old_import_edit(
    import: &ImportLine,
    item: &str,
    [old, new]: [&str; 2],
    news: &[&ImportLine],
    names: [Option<&str>; 2],
    file_lines: &[&str],
    uses: &[&ReferencePlace],
) -> Result<ImportEdit, ImportRefusal> {
    let (line, before, after) = old_path_line(import, old, file_lines)?;
    let refuse = |form: &'static str| ImportRefusal::UnsafeForm { line, form };
    let alias = import.names.first().map(String::as_str);
    let binding = old_binding(alias, names, line, uses)?;
    if binding != "_" && go_binding_used(file_lines, binding, item, uses)? {
        return Err(refuse("an import with another use of the old package"));
    }
    let mut existing = (news.iter())
        .map(|other| other.names.first().map(String::as_str).or(names[1]))
        .filter(|&other| binding == "_" || other != Some("_"))
        .peekable();
    if existing.peek().is_none() {
        return Ok(ImportEdit::Replace { line, text: format!("{before}\"{new}\"{after}") });
    }
    if !existing.any(|other| other == Some(binding)) {
        return Err(refuse(OTHER_NAME));
    }
    let alone = before.split_whitespace().all(|word| word == "import" || Some(word) == alias)
        && (after.trim().is_empty() || after.trim_start().starts_with("//"));
    if !alone {
        return Err(refuse("an import line shared with other code"));
    }
    Ok(ImportEdit::Delete { line })
}

fn old_binding<'a>(
    alias: Option<&'a str>,
    names: [Option<&'a str>; 2],
    line: usize,
    uses: &[&ReferencePlace],
) -> Result<&'a str, ImportRefusal> {
    let refuse = |form| Err(ImportRefusal::UnsafeForm { line, form });
    match (alias, names) {
        (Some("."), _) => refuse("a dot import whose bare uses cannot be checked"),
        (Some("_"), _) if !uses.is_empty() => refuse("a blank import cannot serve a bare or qualified use"),
        (Some(alias), _) => Ok(alias),
        (None, [Some(old), Some(new)]) if old == new => Ok(old),
        _ => refuse("an unaliased import without equal known package names"),
    }
}

fn old_path_line<'a>(
    import: &ImportLine,
    old: &str,
    file_lines: &[&'a str],
) -> Result<(usize, &'a str, &'a str), ImportRefusal> {
    let first = import_line_number(import);
    let quoted = format!("\"{old}\"");
    (file_lines.iter().enumerate())
        .skip(first.saturating_sub(1))
        .take(import.text.matches('\n').count() + 1)
        .filter(|(_, text)| !text.trim_start().starts_with("//"))
        .find_map(|(at, text)| {
            let (before, after) = text.trim_end_matches('\r').split_once(&quoted)?;
            Some((at + 1, before, after))
        })
        .ok_or(ImportRefusal::UnsafeForm { line: first, form: "an import that does not match the file" })
}
