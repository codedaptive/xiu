use super::{
    HeaderFacts, MoveInput, MoveOutcome, MoveRefusal, MoveWrite, apply_line_edits,
    check_move_places, header_lines, import_changes, plan_path_uses, target_changes,
};
use super::import_changes::swift_import_changes;
use crate::ImportEdit;
use std::borrow::Cow;
use std::collections::{BTreeMap, HashSet};
use ting::ImportLine;

pub fn plan_move(
    input: &MoveInput<'_>, refs: &ting::ReferencesAnswer,
) -> Result<Vec<MoveWrite>, MoveRefusal> {
    plan_with_imports(input, refs, |file| {
        let lines: Vec<_> = input.contents[file].lines().collect();
        import_changes(input, file, &input.imports[file], &lines)
    })
}

pub(super) fn plan_with_imports(
    input: &MoveInput<'_>, refs: &ting::ReferencesAnswer,
    importer: impl Fn(&str) -> Result<Vec<ImportEdit>, MoveRefusal>,
) -> Result<Vec<MoveWrite>, MoveRefusal> {
    let refused = |reason| MoveRefusal { outcome: MoveOutcome::Refused, kind: None, reason };
    if matches!(input.language, "go" | "swift") {
        if let Some(module) = input.modules.values().find(|m| m.module_path.is_none()) {
            return Err(refused(format!("{}: no module path", module.file)));
        }
    }
    let contents = &input.contents;
    let source = &input.source.file;
    let a1_start = usize::try_from(input.source.start_line).unwrap_or(usize::MAX);
    let end = usize::try_from(input.source.end_line).unwrap_or(usize::MAX);
    let start = crate::cut_symbol(
        contents[source].as_bytes(), a1_start, end,
        crate::byte_column(contents[source].as_bytes(), a1_start, input.source.start_byte),
        crate::byte_column(contents[source].as_bytes(), end, input.source.end_byte),
        &input.source.name, input.language,
    ).map_err(|error| refused(error.placed(source)))?.symbol.start_line;
    let lines: Vec<_> = contents[source].lines().collect();
    let moved = &lines[start - 1..end];
    let paths = plan_path_uses(input, refs, start..=end)?;
    let rewritten: Vec<_> = paths.moved.iter().map(String::as_str).collect();
    let blanked: Vec<_> = paths.blanked.iter().map(String::as_str).collect();
    check_move_places(input, refs, moved, start, &words(&blanked))?;
    let target: Vec<_> = contents.get(input.target).into_iter().flat_map(|s| s.lines()).collect();
    let mut edits = if input.language == "swift" {
        swift_import_changes(input, refs, start..=end)?
    } else { BTreeMap::new() };
    let (source_imports, target_imports) = header_imports(input, &edits);
    let headers = header_lines(&HeaderFacts {
        name: &input.source.name,
        source_file: source,
        target_file: input.target,
        source_crate: input.modules[source].crate_name.as_deref(),
        target_crate: input.modules[input.target].crate_name.as_deref(),
        source_imports: &source_imports,
        target_imports: &target_imports,
        target_symbols: input.symbols.get(input.target).map_or(&[], Vec::as_slice),
    }, &lines, &target, &words(&rewritten), start..=end).map_err(refused)?;
    edits.entry(source.clone()).or_default().extend((start..=end).map(|line| ImportEdit::Delete { line }));
    if input.language != "swift" {
        for file in input.importers.difference(&paths.path_only) {
            edits.entry(file.clone()).or_default().extend(importer(file)?);
        }
    }
    for (file, changes) in paths.edits {
        edits.entry(file).or_default().extend(changes);
    }
    target_changes(input, &target, headers, &rewritten, &mut edits)?;
    let fallback = input.separators.get(source).map_or("\n", String::as_str);
    edits.into_iter().map(|(path, changes)| {
        let ending = input.separators.get(&path).map_or(fallback, String::as_str);
        let old = contents.get(&path).map_or("", String::as_str);
        let text = apply_line_edits(old, changes, ending)
            .map_err(|why| refused(format!("{path}: {why}")))?;
        Ok(MoveWrite { path, text })
    }).collect()
}

fn header_imports<'a>(
    input: &'a MoveInput<'_>, edits: &BTreeMap<String, Vec<ImportEdit>>,
) -> (Cow<'a, [ImportLine]>, Cow<'a, [ImportLine]>) {
    let mut source = Cow::Borrowed(input.imports[&input.source.file].as_slice());
    let mut target = Cow::Borrowed(input.imports.get(input.target).map_or(&[][..], Vec::as_slice));
    if input.language == "swift" {
        let module = input.modules[input.target].module_path.as_ref();
        source.to_mut().retain(|import| import.from.as_ref().or(import.names.first()) != module);
        if let Some(changes) = edits.get(input.target) {
            target.to_mut().retain(|import| !changes.iter().any(|edit| {
                matches!(edit, ImportEdit::Delete { line } if usize::try_from(import.line) == Ok(*line))
            }));
        }
    }
    (source, target)
}

fn words<'a>(lines: &[&'a str]) -> HashSet<&'a str> {
    lines.iter().flat_map(|line| {
        line.split(|c: char| !c.is_alphanumeric() && c != '_')
    }).collect()
}
