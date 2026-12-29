use super::{MoveInput, MoveOutcome, MoveRefusal, MoveRefusalKind};
use crate::{ImportEdit, ImportRefusal, ModuleCrates, ModulePath};
use std::collections::{BTreeMap, HashSet};
use std::ops::RangeInclusive;
use ting::{ImportLine, PlaceKind, ReferencesAnswer};

pub(crate) fn import_changes(
    facts: &MoveInput<'_>, path: &str, imports: &[ImportLine], lines: &[&str],
) -> Result<Vec<ImportEdit>, MoveRefusal> {
    if facts.language == "swift" {
        return swift_changes(facts, path, imports, lines, false);
    }
    let crates = ModuleCrates {
        old_module: facts.modules[&facts.source.file].crate_name.clone(),
        new_module: facts.modules[facts.target].crate_name.clone(),
        file: facts.modules[path].crate_name.clone(),
    };
    crate::import_edits(
        facts.language, &facts.source.name, &module(facts, &facts.source.file)?, &module(facts, facts.target)?,
        &crates, imports, lines,
    ).map_err(|error| refusal(path, error))
}

pub(super) fn swift_import_changes(
    facts: &MoveInput<'_>, refs: &ReferencesAnswer, moved: RangeInclusive<usize>,
) -> Result<BTreeMap<String, Vec<ImportEdit>>, MoveRefusal> {
    let old = &facts.modules[&facts.source.file].module_path;
    let uses: HashSet<_> = refs.places.iter().filter(|place| {
        let line = usize::try_from(place.line).unwrap_or(usize::MAX);
        place.verified && place.kind == PlaceKind::Use && !(place.file == facts.source.file && moved.contains(&line))
    }).map(|place| place.file.as_str()).collect();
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

fn swift_changes(
    facts: &MoveInput<'_>, path: &str, imports: &[ImportLine], lines: &[&str], verified_use: bool,
) -> Result<Vec<ImportEdit>, MoveRefusal> {
    let new = module(facts, facts.target)?;
    crate::imports::swift_import_edits(
        &facts.source.name, &module(facts, &facts.source.file)?, &new,
        imports, lines, module(facts, path)? == new, verified_use,
    ).map_err(|error| refusal(path, error))
}

fn module(facts: &MoveInput<'_>, path: &str) -> Result<ModulePath, MoveRefusal> {
    facts.modules.get(path).and_then(|m| m.module_path.clone()).map(ModulePath).ok_or_else(|| MoveRefusal {
        outcome: MoveOutcome::Refused, kind: None, reason: format!("{path}: no module path"),
    })
}

fn refusal(path: &str, error: ImportRefusal) -> MoveRefusal {
    let (outcome, kind) = match error {
        ImportRefusal::UnsupportedLanguage { .. } => (MoveOutcome::Unavailable, None),
        _ => (MoveOutcome::Refused, Some(MoveRefusalKind::ImportRefused)),
    };
    MoveRefusal { outcome, kind, reason: format!("{path}: {error}") }
}
