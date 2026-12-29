use super::{MoveInput, MoveOutcome, MoveRefusal, MoveRefusalKind, MoveWrite, plan_with_imports};
use crate::imports::ts_import_edits;
use ting::{PlaceKind, ReferencesAnswer};

pub fn plan_move_ts(
    input: &MoveInput<'_>, refs: &ReferencesAnswer, options: &crate::TsOptions<'_>,
) -> Result<Vec<MoveWrite>, MoveRefusal> {
    if !matches!(input.language, "typescript" | "tsx") {
        return Err(MoveRefusal {
            outcome: MoveOutcome::Unavailable, kind: None, policy: None,
            reason: format!("TypeScript moves are not supported for {}", input.language),
        });
    }
    check_answers(input, refs).map_err(|reason| MoveRefusal {
        outcome: MoveOutcome::Refused, kind: None, policy: None, reason,
    })?;
    plan_with_imports(input, refs, &[], |file| {
        ts_import_edits(input, file, options).map_err(|error| MoveRefusal {
            outcome: MoveOutcome::Refused, kind: Some(MoveRefusalKind::ImportRefused),
            policy: error.policy, reason: format!("{file}: {}", error.reason),
        })
    })
}

fn check_answers(input: &MoveInput<'_>, refs: &ReferencesAnswer) -> Result<(), String> {
    let source = input.source.file.as_str();
    if source == input.target {
        return Err(format!("{source}: target is the source file"));
    }
    if refs.id != input.source.id {
        return Err(format!("{}: missing references", input.source.id));
    }
    for path in [source, input.target] {
        if !input.symbols.contains_key(path) {
            return Err(format!("{path}: missing symbols"));
        }
    }
    for place in refs.places.iter().filter(|p| p.verified && matches!(p.kind, PlaceKind::Use | PlaceKind::Import)) {
        if !input.importers.contains(&place.file) {
            return Err(format!("{}:{}: missing importer", place.file, place.line));
        }
    }
    for path in [source, input.target].into_iter().chain(input.importers.iter().map(String::as_str)) {
        check_file(input, path)?;
    }
    Ok(())
}

fn check_file(input: &MoveInput<'_>, path: &str) -> Result<(), String> {
    let module = input.modules.get(path).filter(|m| m.file == path)
        .ok_or_else(|| format!("{path}: missing module answer"))?;
    if module.module_path.as_deref().is_none_or(str::is_empty) {
        return Err(format!("{path}: no module path"));
    }
    if module.hash.is_none() || !input.contents.contains_key(path) {
        return Err(format!("{path}: move requires an existing file"));
    }
    if !input.imports.contains_key(path) {
        return Err(format!("{path}: missing imports"));
    }
    if !input.separators.contains_key(path) {
        return Err(format!("{path}: missing line separator"));
    }
    Ok(())
}
