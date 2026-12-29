use super::{in_cut, MoveInput};
use std::collections::HashSet;
use std::ops::RangeInclusive;
use ting::{PlaceKind, ReferencesAnswer};

pub(super) fn remaining_uses<'a>(
    facts: &MoveInput<'_>, refs: &'a ReferencesAnswer, moved: RangeInclusive<usize>,
) -> HashSet<&'a str> {
    refs.places.iter().filter(|place| {
        place.verified && place.kind == PlaceKind::Use && !in_cut(place, &facts.source.file, &moved)
    }).map(|place| place.file.as_str()).collect()
}
