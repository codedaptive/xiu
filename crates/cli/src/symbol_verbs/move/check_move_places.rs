use super::{move_error, path_use, top_level, MoveAnswers};
use crate::answer::{Answer, Outcome};
use std::collections::{BTreeMap, HashSet};
use ting::{PlaceKind, ReferencesAnswer};

pub(super) fn check_move_places(
    answers: &MoveAnswers<'_>, refs: &ReferencesAnswer, files: &BTreeMap<String, String>,
    moved: &[&str], start: usize, words: &HashSet<&str>,
) -> Result<(), Box<Answer>> {
    for place in refs.places.iter().filter(|p| p.verified && p.kind == PlaceKind::Use) {
        let reason = match path_use(&files[&place.file], place) {
            Some(false) => continue,
            Some(true) => "cannot rewrite a qualified use",
            None => "invalid reference span",
        };
        return Err(move_error(Outcome::Refused, format!("{}:{}: {reason}", place.file, place.line)));
    }
    let source = answers.source;
    for item in &answers.symbols[&source.file] {
        if item.id == source.id || !top_level(&source.file, item) { continue; }
        if (u32::try_from(start).unwrap_or(u32::MAX)..=source.end_line).contains(&item.start_line) { continue; }
        if words.contains(item.name.as_str()) {
            return Err(move_error(Outcome::Refused, format!("{}:{}: moved text uses {}",
                source.file, item.start_line, item.name)));
        }
    }
    if answers.language == "rust" && !visible(moved, source.start_line, start) {
        if let Some(place) = refs.places.iter().find(|p| p.kind != PlaceKind::Definition && p.file != answers.target) {
            return Err(move_error(Outcome::Refused, format!("{}:{}: move would hide {}",
                place.file, place.line, source.name)));
        }
    }
    Ok(())
}

fn visible(moved: &[&str], start_line: u32, start: usize) -> bool {
    moved.get(usize::try_from(start_line).unwrap_or(usize::MAX).saturating_sub(start))
        .copied().map(refactor::after_outer_attributes)
        .is_some_and(|s| s.starts_with("pub ") || s.starts_with("pub(crate)"))
}
