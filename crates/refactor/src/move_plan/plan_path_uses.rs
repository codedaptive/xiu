use super::{MoveInput, MoveOutcome, MoveRefusal, PathForm, PathUseEdits, import_bound_names, path_use};
use crate::{ImportEdit, ModulePath, spelled};
use std::collections::{BTreeMap, BTreeSet};
use std::ops::RangeInclusive;
use ting::{ImportLine, PlaceKind, ReferencePlace, ReferencesAnswer};

type Replacements = BTreeMap<usize, (usize, String)>;

pub(crate) fn plan_path_uses(
    facts: &MoveInput<'_>, refs: &ReferencesAnswer, moved: RangeInclusive<usize>,
) -> Result<PathUseEdits, MoveRefusal> {
    let mut lines = BTreeMap::<_, Replacements>::new();
    let mut needs_import = BTreeSet::new();
    for place in refs.places.iter().filter(|p| p.verified) {
        let file = &place.file;
        let line = usize::try_from(place.line).unwrap_or(usize::MAX);
        if file == &facts.source.file && moved.contains(&line) {
            continue;
        }
        match place.kind {
            PlaceKind::Import => { needs_import.insert(file); }
            PlaceKind::Use => {
                let changes = lines.entry((file, line)).or_default();
                if !plan_use(facts, place, changes).map_err(|reason| MoveRefusal {
                    outcome: MoveOutcome::Refused, kind: None, reason: format!("{file}:{line}: {reason}"),
                })? {
                    needs_import.insert(file);
                }
            }
            _ => {}
        }
    }
    let mut edits = BTreeMap::<String, Vec<ImportEdit>>::new();
    for ((file, line), changes) in lines {
        let Some((&first, _)) = changes.first_key_value() else { continue };
        let contents = &facts.contents[file];
        let offset = contents[..first].rfind('\n').map_or(0, |i| i + 1);
        let mut text = contents[offset..].lines().next().unwrap_or_default().to_owned();
        for (start, (end, replacement)) in changes.into_iter().rev() {
            text.replace_range(start - offset..end - offset, &replacement);
        }
        edits.entry(file.clone()).or_default().push(ImportEdit::Replace { line, text });
    }
    let path_only = edits.keys().filter(|file| !needs_import.contains(*file)).cloned().collect();
    Ok(PathUseEdits { edits, path_only })
}

fn plan_use(
    facts: &MoveInput<'_>, place: &ReferencePlace, changes: &mut Replacements,
) -> Result<bool, &'static str> {
    let file = &place.file;
    let imports = &facts.imports[file];
    if imports.iter().any(|import| {
        place.line.checked_sub(import.line).and_then(|n| usize::try_from(n).ok())
            .is_some_and(|n| n < import.text.lines().count())
    }) {
        return Ok(false);
    }
    let form = path_use(&facts.contents[file], place).ok_or("invalid reference span")?;
    let (start, end, segments) = match form {
        PathForm::Bare => return Ok(false),
        PathForm::Dotted => return Err("cannot rewrite a qualified use"),
        _ if facts.language != "rust" => return Err("cannot rewrite a qualified use"),
        PathForm::Unread => return Err("a path the writer does not read"),
        PathForm::Path { start, end, segments } => (start, end, segments),
    };
    let module = |path: &str| {
        let info = &facts.modules[path];
        info.module_path.clone().map(ModulePath).map(|name| {
            spelled(&name, info.crate_name.as_deref(), facts.modules[file].crate_name.as_deref())
        }).ok_or("no module path")
    };
    if written(segments, imports)? != module(&facts.source.file)? {
        return Err("a path to another module");
    }
    changes.insert(start, (end, format!("{}::", module(facts.target)?)));
    Ok(true)
}

fn written(mut segments: Vec<String>, imports: &[ImportLine]) -> Result<String, &'static str> {
    let mut bindings = imports.iter().filter(|i| !i.text.starts_with(char::is_whitespace))
        .flat_map(import_bound_names);
    if let Some((_, path)) = bindings.find(|(name, _)| *name == segments[0]) {
        if matches!(path.split("::").next(), Some("" | "self" | "super" | "Self")) {
            return Err("a path the writer does not read");
        }
        segments[0] = path;
    }
    Ok(segments.join("::"))
}
