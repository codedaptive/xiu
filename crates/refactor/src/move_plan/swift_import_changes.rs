use super::import_changes::{remaining_uses, swift_changes};
use super::{MoveInput, MoveRefusal};
use crate::ImportEdit;
use std::collections::BTreeMap;
use std::ops::RangeInclusive;
use ting::ReferencesAnswer;

pub(super) fn swift_import_changes(
    facts: &MoveInput<'_>, refs: &ReferencesAnswer, moved: RangeInclusive<usize>,
) -> Result<BTreeMap<String, Vec<ImportEdit>>, MoveRefusal> {
    let old = &facts.modules[&facts.source.file].module_path;
    let uses = remaining_uses(facts, refs, moved);
    let mut edits = BTreeMap::new();
    for (path, imports) in &facts.imports {
        let verified_use = uses.contains(path.as_str());
        if !verified_use && !imports.iter().any(|i| &i.from == old && i.names.contains(&facts.source.name)) {
            continue;
        }
        let lines: Vec<_> = facts.contents[path].lines().collect();
        let changes = swift_changes(facts, path, imports, &lines, verified_use)?;
        if !changes.is_empty() {
            edits.insert(path.clone(), changes);
        }
    }
    Ok(edits)
}
