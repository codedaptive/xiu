use super::MoveInput;
use crate::place_span;
use std::ptr;
use ting::{PlaceKind, ReferencePlace, ReferencesAnswer};

pub(super) fn swift_distinct_binding(
    facts: &MoveInput<'_>, dependencies: &[ReferencesAnswer], used: &str, name: &str,
) -> bool {
    let Some(source) = facts.contents.get(&facts.source.file) else { return false };
    let mut uses = dependencies.iter()
        .filter(|answer| answer.id != facts.source.id)
        .flat_map(|answer| answer.places.iter().map(move |place| (answer, place)))
        .filter(|(_, p)| p.kind == PlaceKind::Use && p.file == facts.source.file)
        .filter(|(_, p)| token_at(source, p).is_some_and(|word| ptr::eq(word, used)));
    let Some((answer, site)) = uses.next() else { return false };
    if !site.verified || uses.next().is_some() || answer.id.is_empty() { return false; }

    let mut definitions = answer.places.iter().filter(|p| p.kind == PlaceKind::Definition);
    let Some(definition) = definitions.next() else { return false };
    if !definition.verified || definitions.next().is_some() { return false; }
    distinct_from_candidate(facts, definition, used, name)
}

fn distinct_from_candidate(
    facts: &MoveInput<'_>, definition: &ReferencePlace, used: &str, name: &str,
) -> bool {
    let Some(text) = facts.contents.get(&definition.file) else {
        return !definition.file.is_empty() && definition.line > 0 && definition.col < definition.end_col;
    };
    token_at(text, definition).is_some_and(|word| {
        word == name && !ptr::eq(word, name) && !ptr::eq(word, used)
    })
}

fn token_at<'a>(text: &'a str, place: &ReferencePlace) -> Option<&'a str> {
    let (start, end) = place_span(text.as_bytes(), place.line, place.col, place.end_col)?;
    text.get(start..end)
}
