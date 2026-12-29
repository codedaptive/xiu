use super::{
    MoveInput, MoveOutcome, MoveRefusal, PathForm, PathUseEdits, import_bound_names, path_use, relative_import,
};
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
        let inside = file == &facts.source.file && moved.contains(&line);
        let needs_name = match place.kind {
            PlaceKind::Import if !inside => true,
            PlaceKind::Import | PlaceKind::Use => {
                let changes = lines.entry((file, line, inside)).or_default();
                let destination = if inside { facts.target } else { file };
                !plan_use(facts, place, destination, changes).map_err(|reason| MoveRefusal {
                    outcome: MoveOutcome::Refused, kind: None, policy: None, reason: format!("{file}:{line}: {reason}"),
                })?
            }
            _ => false,
        };
        if needs_name && !inside {
            needs_import.insert(file);
        }
    }
    let first_line = *moved.start();
    let mut moved: Vec<_> = facts.contents[&facts.source.file].lines()
        .take(*moved.end()).skip(first_line - 1).map(str::to_owned).collect();
    let mut blanked = moved.clone();
    let mut edits = BTreeMap::<String, Vec<ImportEdit>>::new();
    for ((file, line, inside), changes) in lines {
        let mask = inside.then(|| &mut blanked[line - first_line]);
        let Some(text) = rewrite_line(&facts.contents[file], changes, mask) else { continue };
        if inside {
            moved[line - first_line] = text;
        } else {
            edits.entry(file.clone()).or_default().push(ImportEdit::Replace { line, text });
        }
    }
    let path_only = edits.keys().filter(|file| !needs_import.contains(*file)).cloned().collect();
    Ok(PathUseEdits { edits, path_only, moved, blanked })
}

fn rewrite_line(contents: &str, changes: Replacements, mut mask: Option<&mut String>) -> Option<String> {
    let (&first, _) = changes.first_key_value()?;
    let offset = contents[..first].rfind('\n').map_or(0, |i| i + 1);
    let mut text = contents[offset..].lines().next()?.to_owned();
    for (start, (end, replacement)) in changes.into_iter().rev() {
        let span = start - offset..end - offset;
        if let Some(line) = mask.as_deref_mut() {
            line.replace_range(span.clone(), &" ".repeat(span.len()));
        }
        text.replace_range(span, &replacement);
    }
    Some(text)
}

fn plan_use(
    facts: &MoveInput<'_>, place: &ReferencePlace, destination: &str, changes: &mut Replacements,
) -> Result<bool, &'static str> {
    let file = &place.file;
    let imports = &facts.imports[file];
    let covering = imports.iter().find(|import| {
        place.line.checked_sub(import.line).and_then(|n| usize::try_from(n).ok())
            .is_some_and(|n| n < import.text.lines().count())
    });
    match (place.kind, covering) {
        (PlaceKind::Use, Some(_)) => return Ok(false),
        (PlaceKind::Import, Some(import)) if relative_import(import) => return Err("relative import"),
        _ => {}
    }
    let form = path_use(&facts.contents[file], place).ok_or("invalid reference span")?;
    let (start, end, segments) = match form {
        PathForm::Bare if place.kind == PlaceKind::Import => return Err("a use group in the moved text"),
        PathForm::Bare => return Ok(false),
        PathForm::Dotted => return Err("cannot rewrite a qualified use"),
        _ if facts.language != "rust" => return Err("cannot rewrite a qualified use"),
        PathForm::Unread => return Err("a path the writer does not read"),
        PathForm::Path { start, end, segments } => (start, end, segments),
    };
    let module = |path: &str, context: &str| {
        let info = &facts.modules[path];
        info.module_path.clone().map(ModulePath).map(|name| {
            spelled(&name, info.crate_name.as_deref(), facts.modules[context].crate_name.as_deref())
        }).ok_or("no module path")
    };
    if written(segments, imports, facts)? != module(&facts.source.file, file)? {
        return Err("a path to another module");
    }
    changes.insert(start, (end, format!("{}::", module(facts.target, destination)?)));
    Ok(true)
}

fn written(
    mut segments: Vec<String>, imports: &[ImportLine], facts: &MoveInput<'_>,
) -> Result<String, &'static str> {
    let mut bindings = imports.iter().filter(|i| !i.text.starts_with(char::is_whitespace))
        .flat_map(import_bound_names);
    if let Some((_, path)) = bindings.find(|(name, _)| *name == segments[0]) {
        if matches!(path.split("::").next(), Some("" | "self" | "super" | "Self")) {
            return Err("a path the writer does not read");
        }
        segments[0] = path;
    } else if segments[0] != "crate"
        && !facts.modules.values().any(|info| info.crate_name.as_ref() == Some(&segments[0]))
    {
        return Err("a path the writer does not read");
    }
    Ok(segments.join("::"))
}
