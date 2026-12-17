// codechi:test zut
use super::move_ting_answers_tests::{answers, refs, source};
use super::check_move_places;
use std::collections::{BTreeMap, HashSet};
use ting::{PlaceKind, ReferencePlace};

#[test]
fn visibility_after_outer_lines() {
    let mut symbol = source();
    symbol.start_line = 3;
    symbol.end_line = 3;
    let a = answers(&symbol);
    let mut refs = refs();
    refs.places.push(ReferencePlace { file: "c.rs".into(), line: 1, col: 8, end_col: 9,
        kind: PlaceKind::Import, verified: true });
    let rows = [
        ("pub(crate) fn f() {}", true),
        ("pub fn f() {}", true),
        ("fn f() {}", false),
        ("#[inline] pub fn f() {}", true),
        ("#[inline] #[cfg(feature = \"x\")] pub(crate) fn f() {}", true),
        ("#[doc = \"a]\"] pub fn f() {}", true),
        ("#[inline] fn f() {}", false),
        ("#[doc = r#\"a\"]\"#] pub fn f() {}", true),
        ("#[cfg(any(a[0]))] pub fn f() {}", true),
        ("#[x(']')] pub fn f() {}", true),
        ("#[x('[')] pub fn f() {}", true),
        ("#[x('\"')] pub fn f() {}", true),
        ("#[x('\\'')] pub fn f() {}", true),
        ("#[x(b'\"')] pub fn f() {}", true),
        ("#[doc = r\"\\\"] pub fn f() {}", true),
        ("#[doc = r##\"a\"#]\"##] pub fn f() {}", true),
        ("#[x(br#\"a\"]\"#)] pub fn f() {}", true),
        ("#[x(&'a u8)] pub fn f() {}", true),
        ("#[x(r#type)] pub fn f() {}", true),
    ];
    let failing: Vec<&str> = rows.iter()
        .filter(|(code, safe)| {
            let moved = ["/// doc", "#[cfg(test)]", *code];
            check_move_places(&a, &refs, &BTreeMap::new(), &moved, 1, &HashSet::new()).is_ok() != *safe
        })
        .map(|(code, _)| *code)
        .collect();
    assert!(failing.is_empty(), "{failing:#?}");
}
