// codechi:test zit
use crate::order_places::order_places;
use crate::place::Place;
use crate::place_kind::PlaceKind::{self, Definition, Use};
use crate::refusal::Refusal;

const CONTENT: &[u8] = b"fn Get() {}\nGet();\n";

fn place(start_byte: usize, end_byte: usize, kind: PlaceKind) -> Place {
    Place { start_byte, end_byte, kind, verified: true }
}

fn refused(place: Place, line: usize, reason: &str) -> Result<Vec<Place>, Refusal> {
    Err(Refusal { place, line, reason: reason.to_string() })
}

/// A case label, the places given, and the answer expected.
type Row = (&'static str, Vec<Place>, Result<Vec<Place>, Refusal>);

#[test]
fn order_places_rows() {
    let def = place(3, 6, Definition);
    let call = place(12, 15, Use);
    let unverified_call = Place { verified: false, ..call };
    let rows: [Row; 9] = [
        ("duplicates collapse", vec![def, call, def], Ok(vec![def, call])),
        ("unsorted input sorted", vec![call, def], Ok(vec![def, call])),
        ("touching accepted", vec![place(15, 17, Use), call], Ok(vec![call, place(15, 17, Use)])),
        (
            "overlap refused",
            vec![place(12, 15, Use), place(13, 17, Use)],
            refused(
                place(13, 17, Use),
                2,
                "the places at line 2 overlap: bytes 12..15 (use, verified) and bytes 13..17 (use, verified)",
            ),
        ),
        (
            "same span, different kind refused",
            vec![call, place(12, 15, Definition)],
            refused(
                place(12, 15, Definition),
                2,
                "the places at line 2 overlap: bytes 12..15 (use, verified) and bytes 12..15 (definition, verified)",
            ),
        ),
        ("identical duplicates on one span collapse", vec![call, call], Ok(vec![call])),
        (
            "same span, different verified refused",
            vec![call, unverified_call],
            refused(
                unverified_call,
                2,
                "the places at line 2 overlap: bytes 12..15 (use, verified) and bytes 12..15 (use, unverified)",
            ),
        ),
        (
            "past the end refused",
            vec![def, place(17, 30, Use)],
            refused(place(17, 30, Use), 2, "the place at line 2 is outside the file"),
        ),
        (
            "empty span refused",
            vec![place(3, 3, Use)],
            refused(place(3, 3, Use), 1, "the place at line 1 is outside the file"),
        ),
    ];
    for (case, places, expected) in rows {
        assert_eq!(order_places(CONTENT, &places), expected, "{case}");
    }
}
