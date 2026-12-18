use super::{import_changes, move_error, MoveAnswers, MoveFiles};
use crate::answer::{Answer, Outcome, RefusalKind};
use refactor::{ImportEdit, ModulePath, ReferenceSite, TargetFacts, TargetFile, TargetRefusal};
use std::collections::BTreeMap;

type Changes = BTreeMap<String, Vec<ImportEdit>>;

pub(super) fn target_changes(
    a: &MoveAnswers<'_>, files: &MoveFiles, target: &[&str], headers: Vec<String>, moved: &[&str], edits: &mut Changes,
) -> Result<(), Box<Answer>> {
    let headers = if a.modules[a.target].hash.is_none() {
        new_target(a, files, &headers, edits)?
    } else { headers };
    let changes = edits.entry(a.target.into()).or_default();
    let mut insert = |line, text: &str| changes.push(ImportEdit::InsertAfter { line, text: text.into() });
    if !headers.is_empty() {
        let after = header_position(a, target)?;
        for header in &headers { insert(after, header); }
    }
    if !target.is_empty() || !headers.is_empty() { insert(target.len(), ""); }
    for line in moved { insert(target.len(), line); }
    Ok(())
}

fn header_position(a: &MoveAnswers<'_>, lines: &[&str]) -> Result<usize, Box<Answer>> {
    if lines.is_empty() { return Ok(0); }
    let last = a.imports[a.target].iter().filter_map(|i| {
        let index = usize::try_from(i.line).ok()?.checked_sub(1)?;
        let line = lines.get(index)?;
        (!line.starts_with(char::is_whitespace)).then(|| index + i.text.lines().count())
    }).max();
    if let Some(line) = last { return Ok(line); }
    let changes = import_changes(a, a.target, &[], lines)?;
    Ok(changes.iter().find_map(|edit| match edit {
        ImportEdit::InsertAfter { line, .. } => Some(*line),
        _ => None,
    }).unwrap_or(0))
}

fn new_target(
    a: &MoveAnswers<'_>, files: &MoveFiles, headers: &[String], edits: &mut Changes,
) -> Result<Vec<String>, Box<Answer>> {
    let new = &a.modules[a.target];
    let parent = new.parent.as_deref();
    let parent_lines: Vec<_> = parent.and_then(|p| files.contents.get(p))
        .into_iter().flat_map(|s| s.lines()).collect();
    let references: Vec<_> = a.importers.iter().map(|file| ReferenceSite {
        file: file.clone(), crate_name: a.modules[file].crate_name.clone(),
    }).collect();
    let module = new.module_path.clone().ok_or_else(|| {
        move_error(Outcome::Refused, format!("{}: no module path", a.target))
    })?;
    let facts = TargetFacts {
        module: &ModulePath(module), parent, crate_name: new.crate_name.as_deref(),
        header_lines: headers, parent_lines: &parent_lines, references: &references,
        folder_has_init: files.folder_has_init, siblings_have_init: files.siblings_have_init,
    };
    let path = parent.unwrap_or(a.target);
    match refactor::plan_target_file(a.language, &facts) {
        Ok(TargetFile::Rust { lines, parent_edit }) => {
            edits.entry(path.into()).or_default().push(parent_edit);
            Ok(lines)
        }
        Ok(TargetFile::Python { lines, init_file }) => {
            if init_file { edits.entry(files.init_path.clone()).or_default(); }
            Ok(lines)
        }
        Err(e) => {
            let outcome = match e {
                TargetRefusal::UnsupportedLanguage { .. } => Outcome::Unavailable,
                _ => Outcome::Refused,
            };
            let mut answer = move_error(outcome, format!("{path}: {e}"));
            answer.kind = (outcome == Outcome::Refused).then_some(RefusalKind::TargetRefused);
            Err(answer)
        }
    }
}
