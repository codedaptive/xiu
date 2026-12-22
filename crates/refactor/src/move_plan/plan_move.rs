use super::{
    HeaderFacts, MoveInput, MoveOutcome, MoveRefusal, MoveWrite, apply_line_edits,
    check_move_places, header_lines, import_changes, target_changes,
};
use crate::{CutSymbolRefusal, ImportEdit};
use std::collections::{BTreeMap, HashSet};

pub fn plan_move(
    input: &MoveInput<'_>, refs: &ting::ReferencesAnswer,
) -> Result<Vec<MoveWrite>, MoveRefusal> {
    let refused = |reason| MoveRefusal { outcome: MoveOutcome::Refused, kind: None, reason };
    let contents = &input.contents;
    let source = &input.source.file;
    let a1_start = usize::try_from(input.source.start_line).unwrap_or(usize::MAX);
    let end = usize::try_from(input.source.end_line).unwrap_or(usize::MAX);
    let start = crate::cut_symbol(
        contents[source].as_bytes(), a1_start, end, &input.source.name, input.language,
    ).map_err(|error| refused(match error {
        CutSymbolRefusal::Lines(r) => match r.line() {
            Some(line) => format!("{source}:{line}: {}", r.reason()),
            None => format!("{source}: {}", r.reason()),
        },
        CutSymbolRefusal::Remove(e) => format!("{source}: {e}"),
    }))?.symbol.start_line;
    let lines: Vec<_> = contents[source].lines().collect();
    let moved = &lines[start - 1..end];
    let words: HashSet<_> = moved.iter().flat_map(|line| {
        line.split(|c: char| !c.is_alphanumeric() && c != '_')
    }).collect();
    check_move_places(input, refs, moved, start, &words)?;
    let target: Vec<_> = contents.get(input.target).into_iter().flat_map(|s| s.lines()).collect();
    let headers = header_lines(&HeaderFacts {
        name: &input.source.name,
        source_file: source,
        target_file: input.target,
        source_crate: input.modules[source].crate_name.as_deref(),
        target_crate: input.modules[input.target].crate_name.as_deref(),
        source_imports: &input.imports[source],
        target_imports: input.imports.get(input.target).map_or(&[], Vec::as_slice),
        target_symbols: input.symbols.get(input.target).map_or(&[], Vec::as_slice),
    }, &lines, &target, &words).map_err(refused)?;
    let mut edits: BTreeMap<String, Vec<ImportEdit>> = BTreeMap::new();
    edits.insert(source.clone(), (start..=end).map(|line| ImportEdit::Delete { line }).collect());
    for file in &input.importers {
        let lines: Vec<_> = contents[file].lines().collect();
        let changes = import_changes(input, file, &input.imports[file], &lines)?;
        edits.entry(file.clone()).or_default().extend(changes);
    }
    target_changes(input, &target, headers, moved, &mut edits)?;
    let fallback = input.separators.get(source).map_or("\n", String::as_str);
    edits.into_iter().map(|(path, changes)| {
        let ending = input.separators.get(&path).map_or(fallback, String::as_str);
        let old = contents.get(&path).map_or("", String::as_str);
        let text = apply_line_edits(old, changes, ending)
            .map_err(|why| refused(format!("{path}: {why}")))?;
        Ok(MoveWrite { path, text })
    }).collect()
}
