use super::{path_use, top_level, MoveInput, MoveOutcome, MoveRefusal};
use std::collections::HashSet;
use ting::{PlaceKind, ReferencesAnswer};

pub(crate) fn check_move_places(
    facts: &MoveInput<'_>, refs: &ReferencesAnswer,
    moved: &[&str], start: usize, words: &HashSet<&str>,
) -> Result<(), MoveRefusal> {
    let refused = |reason| MoveRefusal { outcome: MoveOutcome::Refused, kind: None, reason };
    for place in refs.places.iter().filter(|p| p.verified && p.kind == PlaceKind::Use) {
        let reason = match path_use(&facts.contents[&place.file], place) {
            Some(false) => continue,
            Some(true) => "cannot rewrite a qualified use",
            None => "invalid reference span",
        };
        return Err(refused(format!("{}:{}: {reason}", place.file, place.line)));
    }
    let source = facts.source;
    if let Some(item) = used_symbol(facts, start, words) {
        return Err(refused(format!("{}:{}: moved text uses {}", source.file, item.start_line, item.name)));
    }
    if facts.language == "rust" && !visible(moved, source.start_line, start) {
        if let Some(place) = refs.places.iter().find(|p| p.kind != PlaceKind::Definition && p.file != facts.target) {
            return Err(refused(format!("{}:{}: move would hide {}", place.file, place.line, source.name)));
        }
    }
    Ok(())
}

fn used_symbol<'a>(facts: &'a MoveInput<'_>, start: usize, words: &HashSet<&str>) -> Option<&'a ting::FileSymbol> {
    let source = facts.source;
    let span = u32::try_from(start).unwrap_or(u32::MAX)..=source.end_line;
    facts.symbols[&source.file].iter().find(|item| {
        item.id != source.id && top_level(&source.file, item)
            && !span.contains(&item.start_line) && words.contains(item.name.as_str())
    })
}

fn visible(moved: &[&str], start_line: u32, start: usize) -> bool {
    moved.get(usize::try_from(start_line).unwrap_or(usize::MAX).saturating_sub(start))
        .copied().map(|line| crate::rust_line_code::rust_line_code(line).unwrap_or_else(|| line.to_owned()))
        .as_deref().map(crate::after_outer_attributes)
        .is_some_and(|s| s.starts_with("pub ") || s.starts_with("pub(crate)"))
}
