use super::{apply_line_edits, check_move_places, header_lines, import_changes, move_error,
    target_changes, MoveAnswers, MoveFiles};
use crate::symbol_verbs::lines_refusal;
use crate::answer::{Answer, Outcome};
use refactor::ImportEdit;
use std::collections::{BTreeMap, HashSet};
use ting::ReferencesAnswer;

type Write = (String, Option<String>, u64, Vec<u8>, edits::LinesChanged, files::Eol);

pub(super) fn plan_move_files(
    files: &MoveFiles, a: &MoveAnswers<'_>, refs: &ReferencesAnswer,
) -> Result<Vec<Write>, Box<Answer>> {
    let contents = &files.contents;
    let source = &a.source.file;
    let lines: Vec<_> = contents[source].lines().collect();
    let target: Vec<_> = contents.get(a.target).into_iter().flat_map(|s| s.lines()).collect();
    let a1_start = usize::try_from(a.source.start_line).unwrap_or(usize::MAX);
    let end = usize::try_from(a.source.end_line).unwrap_or(usize::MAX);
    let start = refactor::symbol_lines(&contents[source], a1_start, end, a.language)
        .map_err(|why| move_error(Outcome::Refused, lines_refusal(source, &why)))?.start_line;
    refactor::remove_symbol_lines(contents[source].as_bytes(), start, end, &a.source.name)
        .map_err(|e| move_error(Outcome::Refused, format!("{source}: {e}")))?;
    let moved = &lines[start - 1..end];
    let words: HashSet<_> = moved.iter().flat_map(|line| {
        line.split(|c: char| !c.is_alphanumeric() && c != '_')
    }).collect();
    check_move_places(a, refs, contents, moved, start, &words)?;
    let headers = header_lines(a, &lines, &target, &words)?;
    let mut edits: BTreeMap<String, Vec<ImportEdit>> = BTreeMap::new();
    edits.insert(source.clone(), (start..=end).map(|line| ImportEdit::Delete { line }).collect());
    for file in &a.importers {
        let lines: Vec<_> = contents[file].lines().collect();
        let changes = import_changes(a, file, &a.imports[file], &lines)?;
        edits.entry(file.clone()).or_default().extend(changes);
    }
    target_changes(a, files, &target, headers, moved, &mut edits)?;
    let eol = files::detect_eol(&contents[source]);
    edits.into_iter().map(|(path, changes)| {
        let original = contents.get(&path);
        let ending = original.map_or(eol, |s| files::detect_eol(s));
        let old = original.map_or("", String::as_str);
        let text = apply_line_edits(old, changes, ending)
            .map_err(|why| move_error(Outcome::Refused, format!("{path}: {why}")))?;
        let hash = original.map(|s| files::hash_bytes(s.as_bytes()));
        let chars = old.chars().count().try_into().unwrap_or(u64::MAX);
        let changed = span(old, &text);
        Ok((path, hash, chars, text.into_bytes(), changed, ending))
    }).collect()
}

fn span(old: &str, new: &str) -> edits::LinesChanged {
    let start = old.bytes().zip(new.bytes()).take_while(|(a, b)| a == b).count();
    let suffix = old.bytes().rev().zip(new.bytes().rev()).take_while(|(a, b)| a == b).count();
    edits::line_span(new, start, new.len() - suffix)
}
