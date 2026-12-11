// The Rust writer's refusal of an import that binds the moved item's name to something else.

use super::ImportRefusal;
use super::bound_name::bound_name;
use super::import_name::ImportName;
use super::rust_use::RustUse;

/// The clash refusal the writer's doc names. The names the item is bound by: each old entry's alias or name, else the
/// item's own; an entry not the item is any entry of a third module, or another item of the old or new module.
pub(crate) fn rust_refuse_clash(
    uses: &[(usize, RustUse)],
    olds: &[(RustUse, ImportName)],
    item: &str,
    modules: [&str; 2],
) -> Result<(), ImportRefusal> {
    let mut binds: Vec<String> = olds.iter().map(|(_, entry)| bound_name(entry)).collect();
    if binds.is_empty() {
        binds.push(item.to_string());
    }
    let is_item = |parsed: &RustUse, name: &ImportName| name.name == item && modules.contains(&parsed.module.as_str());
    let clash = uses.iter().find(|(_, parsed)| {
        (parsed.names.iter()).any(|name| !is_item(parsed, name) && binds.contains(&bound_name(name)))
    });
    let form = "a different item of the same name";
    clash.map_or(Ok(()), |(line, _)| Err(ImportRefusal::UnsafeForm { line: *line, form }))
}
