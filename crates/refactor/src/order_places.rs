use crate::line_of::line_of;
use crate::place::Place;
use ting::PlaceKind;
use crate::refusal::Refusal;

pub(crate) fn order_places(content: &[u8], places: &[Place]) -> Result<Vec<Place>, Refusal> {
    if let Some(outside) = places
        .iter()
        .find(|place| place.start_byte >= place.end_byte || place.end_byte > content.len())
    {
        let line = line_of(content, outside.start_byte);
        return Err(Refusal {
            place: *outside,
            line,
            reason: format!("the place at line {line} is outside the file"),
        });
    }
    let mut ordered = places.to_vec();
    ordered.sort_by_key(|place| (place.start_byte, place.end_byte));
    ordered.dedup();
    // Sorted by start, any overlapping pair implies an overlapping neighbour pair, so neighbours are enough.
    if let Some(pair) = ordered.windows(2).find(|pair| pair[1].start_byte < pair[0].end_byte) {
        let line = line_of(content, pair[1].start_byte);
        return Err(Refusal {
            place: pair[1],
            line,
            reason: format!(
                "the places at line {line} overlap: bytes {}..{} ({}, {}) and bytes {}..{} ({}, {})",
                pair[0].start_byte,
                pair[0].end_byte,
                kind_name(pair[0].kind),
                verified_name(pair[0].verified),
                pair[1].start_byte,
                pair[1].end_byte,
                kind_name(pair[1].kind),
                verified_name(pair[1].verified),
            ),
        });
    }
    Ok(ordered)
}

fn kind_name(kind: PlaceKind) -> &'static str {
    match kind {
        PlaceKind::Definition => "definition",
        PlaceKind::Use => "use",
        PlaceKind::Import => "import",
        PlaceKind::TestName => "test-name",
    }
}

fn verified_name(verified: bool) -> &'static str {
    if verified { "verified" } else { "unverified" }
}
