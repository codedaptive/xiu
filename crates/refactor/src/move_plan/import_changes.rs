use super::{MoveInput, MoveOutcome, MoveRefusal, MoveRefusalKind};
use crate::{ImportEdit, ImportRefusal, ModuleCrates, ModulePath};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::ops::RangeInclusive;
use ting::{ImportLine, PlaceKind, ReferencePlace, ReferencesAnswer};

#[path = "swift_import_changes.rs"]
mod swift_import_changes;
pub(super) use swift_import_changes::swift_import_changes;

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

fn is_remaining_use(place: &ReferencePlace, source: &str, moved: &RangeInclusive<usize>) -> bool {
    let line = usize::try_from(place.line).unwrap_or(usize::MAX);
    place.verified && place.kind == PlaceKind::Use && !(place.file == source && moved.contains(&line))
}

fn remaining_uses<'a>(
    facts: &MoveInput<'_>, refs: &'a ReferencesAnswer, moved: RangeInclusive<usize>,
) -> HashSet<&'a str> {
    refs.places.iter().filter(|place| is_remaining_use(place, &facts.source.file, &moved))
        .map(|place| place.file.as_str()).collect()
}

pub(super) fn go_import_changes(
    facts: &MoveInput<'_>, refs: &ReferencesAnswer, moved: RangeInclusive<usize>,
) -> Result<BTreeMap<String, Vec<ImportEdit>>, MoveRefusal> {
    let old = module(facts, &facts.source.file)?;
    let new = module(facts, facts.target)?;
    let mut edits = BTreeMap::new();
    if old == new { return Ok(edits); }
    let names = [facts.source.file.as_str(), facts.target].map(|file| facts.modules[file].package_name.as_deref());
    let mut uses = HashMap::<_, Vec<_>>::new();
    if refs.id == facts.source.id {
        for place in refs.places.iter().filter(|place| is_remaining_use(place, &facts.source.file, &moved)) {
            uses.entry(place.file.as_str()).or_default().push(place);
        }
    }
    for path in &facts.importers {
        if module(facts, path)? == new { continue; }
        let lines: Vec<_> = facts.contents[path].lines().collect();
        let changes = crate::imports::go_import_edits(
            &facts.source.name, &old, &new, &facts.imports[path], &lines, names,
            uses.get(path.as_str()).map_or(&[], Vec::as_slice),
        ).map_err(|error| refusal(path, error))?;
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
        outcome: MoveOutcome::Refused, kind: None, policy: None, reason: format!("{path}: no module path"),
    })
}

fn refusal(path: &str, error: ImportRefusal) -> MoveRefusal {
    let (outcome, kind) = match error {
        ImportRefusal::UnsupportedLanguage { .. } => (MoveOutcome::Unavailable, None),
        _ => (MoveOutcome::Refused, Some(MoveRefusalKind::ImportRefused)),
    };
    MoveRefusal { outcome, kind, policy: None, reason: format!("{path}: {error}") }
}
