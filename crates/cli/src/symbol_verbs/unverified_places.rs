use crate::answer::Unverified;
use ting::{PlaceKind, ReferencesAnswer};

pub fn unverified_places(answer: &ReferencesAnswer) -> Vec<Unverified> {
    answer.places.iter()
        .filter(|p| !p.verified && p.kind != PlaceKind::TestName)
        .map(|p| Unverified { file: p.file.clone(), line: p.line, column: p.col })
        .collect()
}
