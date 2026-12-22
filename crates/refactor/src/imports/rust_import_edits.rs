use super::attribute_lines_above::attribute_lines_above;
use super::bound_name::bound_name;
use super::import_line_number::import_line_number;
use super::import_name::ImportName;
use super::import_text_at::import_text_at;
use super::rust_insert_after::rust_insert_after;
use super::rust_old_use_edits::rust_old_use_edits;
use super::rust_read_touching::rust_read_touching;
use super::rust_refuse_clash::rust_refuse_clash;
use super::rust_use::RustUse;
use super::sort_edits::sort_edits;
use super::{ImportEdit, ImportRefusal, ModuleCrates, ModulePath};
use ting::ImportLine;

pub(crate) fn rust_import_edits(
    item: &str,
    old_module: &ModulePath,
    new_module: &ModulePath,
    crates: &ModuleCrates,
    imports: &[ImportLine],
    file_lines: &[&str],
) -> Result<Vec<ImportEdit>, ImportRefusal> {
    let file = crates.file.as_deref();
    let old = spelled(old_module, crates.old_module.as_deref(), file);
    let new = spelled(new_module, crates.new_module.as_deref(), file);
    let (old, new) = (old.as_str(), new.as_str());
    let imports = (imports.iter().map(|import| import_text_at(import, file_lines))).collect::<Result<Vec<_>, _>>()?;
    let by_item = rust_read_touching(&[item.to_string()], old, &imports)?;
    let words: Vec<String> = (std::iter::once(item.to_string()))
        .chain(old_entries(&by_item, item, old).iter().map(|(_, entry)| bound_name(entry)))
        .collect();
    let uses = rust_read_touching(&words, old, &imports)?;
    let olds = old_entries(&uses, item, old);
    let mut new_binds = new_binds(&uses, item, new, file_lines)?;
    rust_refuse_clash(&uses, &olds, item, [old, new])?;
    let insert_at = insert_line(&imports, file_lines);
    let mut edits = rust_old_use_edits(&olds, new, &mut new_binds, insert_at, file_lines)?;
    if olds.is_empty() && !new_binds.iter().any(|name| name == item) {
        edits.push(ImportEdit::InsertAfter {
            line: insert_at,
            text: format!("use {new}::{item};"),
        });
    }
    sort_edits(&mut edits);
    Ok(edits)
}

fn spelled(module: &ModulePath, module_crate: Option<&str>, file_crate: Option<&str>) -> String {
    let path = module.0.as_str();
    let rest = path.strip_prefix("crate").filter(|rest| rest.is_empty() || rest.starts_with("::"));
    match (module_crate, rest) {
        (Some(lib), Some(rest)) if file_crate != Some(lib) => format!("{lib}{rest}"),
        _ => path.to_string(),
    }
}

fn old_entries(uses: &[(usize, RustUse)], item: &str, old: &str) -> Vec<(RustUse, ImportName)> {
    (uses.iter().filter(|(_, parsed)| parsed.module == old))
        .filter_map(|(_, parsed)| Some((parsed.clone(), parsed.names.iter().find(|n| n.name == item)?.clone())))
        .collect()
}

fn new_binds(uses: &[(usize, RustUse)], item: &str, new: &str, lines: &[&str]) -> Result<Vec<String>, ImportRefusal> {
    let mut binds = Vec::new();
    for (line, parsed) in uses.iter().filter(|(_, parsed)| parsed.module == new) {
        for name in parsed.names.iter().filter(|name| name.name == item) {
            if !attribute_lines_above(*line, lines)?.is_empty() {
                return Err(ImportRefusal::UnsafeForm { line: *line, form: "an attributed use of the new module" });
            }
            binds.push(bound_name(name));
        }
    }
    Ok(binds)
}

fn insert_line(imports: &[ImportLine], file_lines: &[&str]) -> usize {
    (imports.iter().filter(|import| !import.text.starts_with(char::is_whitespace)))
        .map(|import| import_line_number(import) + import.text.matches('\n').count())
        .max()
        .unwrap_or_else(|| rust_insert_after(file_lines))
}
