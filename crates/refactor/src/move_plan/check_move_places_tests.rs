// codechi:test zit
use super::check_move_places::check_move_places;
use super::move_input_tests::{input, refs, source};
use super::move_outcome::MoveOutcome;
use super::move_refusal::MoveRefusal;
use std::collections::HashSet;
use ting::{PlaceKind, ReferencePlace};

#[test]
fn check_move_places_visibility_rows() {
    let mut symbol = source();
    symbol.start_line = 3;
    symbol.end_line = 3;
    let a = input(&symbol);
    let mut references = refs();
    references.places.push(ReferencePlace {
        file: "c.rs".into(), line: 1, col: 8, end_col: 9, kind: PlaceKind::Import, verified: true,
    });
    let rows = [
        ("crate visibility", "pub(crate) fn f() {}", true),
        ("public", "pub fn f() {}", true),
        ("private", "fn f() {}", false),
        ("attributed public", "#[inline] pub fn f() {}", true),
        ("multiple attributes", "#[inline] #[cfg(feature = \"x\")] pub(crate) fn f() {}", true),
        ("attributed private", "#[inline] fn f() {}", false),
        ("comment after attribute", "#[inline] /* x */ pub fn f() {}", true),
        ("block comment before pub", "/* x */ pub fn f() {}", true),
        ("comment inside the visibility", "pub(/* c */crate) fn f() {}", true),
        ("unclosed block comment", "/* x pub fn f() {}", false),
        ("code then unclosed block comment", "pub fn f() {} /* open", true),
    ];
    for (name, code, visible) in rows {
        let moved = ["/// doc", "#[cfg(test)]", code];
        let expected = if visible { Ok(()) } else { Err(MoveRefusal {
            outcome: MoveOutcome::Refused, kind: None, reason: "c.rs:1: move would hide f".into(),
        }) };
        assert_eq!(check_move_places(&a, &references, &moved, 1, &HashSet::new()),
            expected, "{name}");
    }
    let mut span = source();
    span.start_line = 3;
    span.end_line = 5;
    let facts = input(&span);
    let moved = ["fn f() {", "    f();", "}"];
    for (name, line, expected) in [
        ("private recursive call", 4, Ok(())),
        ("private outside call", 7, Err(MoveRefusal {
            outcome: MoveOutcome::Refused, kind: None, reason: "a.rs:7: move would hide f".into(),
        })),
    ] {
        let mut answer = refs();
        answer.places.push(ReferencePlace {
            file: "a.rs".into(), line, col: 4, end_col: 5, kind: PlaceKind::Use, verified: true,
        });
        assert_eq!(check_move_places(&facts, &answer, &moved, 3, &HashSet::new()), expected, "{name}");
    }
}
