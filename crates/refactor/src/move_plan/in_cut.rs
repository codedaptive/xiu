use std::ops::RangeInclusive;
use ting::ReferencePlace;

pub(super) fn in_cut(place: &ReferencePlace, source: &str, moved: &RangeInclusive<usize>) -> bool {
    let line = usize::try_from(place.line).unwrap_or(usize::MAX);
    place.file == source && moved.contains(&line)
}
