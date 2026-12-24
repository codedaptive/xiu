use super::{top_level, MoveInput, MoveOutcome, MoveRefusal};
use crate::language::Language;
use crate::lexeme_line_code::lexeme_line_code;
use std::collections::HashSet;
use std::ops::RangeInclusive;
use ting::{PlaceKind, ReferencesAnswer};

pub(crate) fn check_move_places(
    facts: &MoveInput<'_>, refs: &ReferencesAnswer,
    moved: &[&str], start: usize, words: &HashSet<&str>,
) -> Result<(), MoveRefusal> {
    let refused = |reason| MoveRefusal { outcome: MoveOutcome::Refused, kind: None, reason };
    let source = facts.source;
    let span = u32::try_from(start).unwrap_or(u32::MAX)..=source.end_line;
    if let Some(item) = used_symbol(facts, &span, words) {
        return Err(refused(format!("{}:{}: moved text uses {}", source.file, item.start_line, item.name)));
    }
    if facts.language == "rust" && !visible(moved, source.start_line, start) {
        if let Some(place) = refs.places.iter().find(|p| {
            p.kind != PlaceKind::Definition && p.file != facts.target
                && !(p.file == source.file && span.contains(&p.line))
        }) {
            return Err(refused(format!("{}:{}: move would hide {}", place.file, place.line, source.name)));
        }
    }
    Ok(())
}

fn used_symbol<'a>(
    facts: &'a MoveInput<'_>, span: &RangeInclusive<u32>, words: &HashSet<&str>,
) -> Option<&'a ting::FileSymbol> {
    let source = facts.source;
    facts.symbols[&source.file].iter().find(|item| {
        item.id != source.id && top_level(&source.file, item)
            && !span.contains(&item.start_line) && words.contains(item.name.as_str())
    })
}

fn visible(moved: &[&str], start_line: u32, start: usize) -> bool {
    moved.get(usize::try_from(start_line).unwrap_or(usize::MAX).saturating_sub(start))
        .copied().map(|line| lexeme_line_code(line, Language::Rust).unwrap_or_else(|| line.to_owned()))
        .as_deref().map(crate::after_outer_attributes)
        .is_some_and(|s| s.starts_with("pub ") || s.starts_with("pub(crate)"))
}
