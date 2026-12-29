use super::{import_changes, MoveInput, MoveOutcome, MoveRefusal, MoveRefusalKind};
use crate::imports::go_package_line;
use crate::{ImportEdit, ModulePath, ReferenceSite, TargetFacts, TargetFile, TargetRefusal};
use std::collections::BTreeMap;

type Changes = BTreeMap<String, Vec<ImportEdit>>;

pub(crate) fn target_changes(
    facts: &MoveInput<'_>, target: &[&str], headers: Vec<String>, moved: &[&str], edits: &mut Changes,
) -> Result<(), MoveRefusal> {
    let headers = if facts.modules[facts.target].hash.is_none() {
        new_target(facts, &headers, edits)?
    } else { headers };
    let changes = edits.entry(facts.target.into()).or_default();
    let mut insert = |line, text: &str| changes.push(ImportEdit::InsertAfter { line, text: text.into() });
    if !headers.is_empty() {
        let after = header_position(facts, target)?;
        for header in &headers { insert(after, header); }
    }
    if !target.is_empty() || !headers.is_empty() { insert(target.len(), ""); }
    for line in moved { insert(target.len(), line); }
    Ok(())
}

fn header_position(facts: &MoveInput<'_>, lines: &[&str]) -> Result<usize, MoveRefusal> {
    let last = facts.imports.get(facts.target).into_iter().flatten().filter_map(|i| {
        let index = usize::try_from(i.line).ok()?.checked_sub(1)?;
        let line = lines.get(index)?;
        (!line.starts_with(char::is_whitespace)).then(|| index + i.text.lines().count())
    }).max();
    if let Some(line) = last { return Ok(line); }
    if facts.language == "go" {
        return go_package_line(lines).map_err(|error| MoveRefusal {
            outcome: MoveOutcome::Refused, kind: Some(MoveRefusalKind::ImportRefused),
            policy: None, reason: format!("{}: {error}", facts.target),
        });
    }
    if lines.is_empty() { return Ok(0); }
    let changes = import_changes(facts, facts.target, &[], lines)?;
    Ok(changes.iter().find_map(|edit| match edit {
        ImportEdit::InsertAfter { line, .. } => Some(*line),
        _ => None,
    }).unwrap_or(0))
}

fn new_target(
    facts: &MoveInput<'_>, headers: &[String], edits: &mut Changes,
) -> Result<Vec<String>, MoveRefusal> {
    let new = &facts.modules[facts.target];
    let parent = new.parent.as_deref();
    let parent_lines: Vec<_> = parent.and_then(|p| facts.contents.get(p))
        .into_iter().flat_map(|s| s.lines()).collect();
    let references: Vec<_> = facts.importers.iter().map(|file| ReferenceSite {
        file: file.clone(), crate_name: facts.modules[file].crate_name.clone(),
    }).collect();
    let module = new.module_path.clone().ok_or_else(|| MoveRefusal {
        outcome: MoveOutcome::Refused, kind: None, policy: None, reason: format!("{}: no module path", facts.target),
    })?;
    let target_facts = TargetFacts {
        module: &ModulePath(module), parent, crate_name: new.crate_name.as_deref(),
        header_lines: headers, parent_lines: &parent_lines, references: &references,
        folder_has_init: facts.folder_has_init, siblings_have_init: facts.siblings_have_init,
    };
    let path = parent.unwrap_or(facts.target);
    match crate::plan_target_file(facts.language, &target_facts) {
        Ok(TargetFile::Rust { lines, parent_edit }) => {
            edits.entry(path.into()).or_default().push(parent_edit);
            Ok(lines)
        }
        Ok(TargetFile::Python { lines, init_file }) => {
            if init_file { edits.entry(facts.init_path.clone()).or_default(); }
            Ok(lines)
        }
        Err(e) => {
            let (outcome, kind) = match e {
                TargetRefusal::UnsupportedLanguage { .. } => (MoveOutcome::Unavailable, None),
                _ => (MoveOutcome::Refused, Some(MoveRefusalKind::TargetRefused)),
            };
            Err(MoveRefusal { outcome, kind, policy: None, reason: format!("{path}: {e}") })
        }
    }
}
