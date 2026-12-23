// codechi:test zut
use super::bound_at::bound_at;
use super::form::Form;
use std::ops::Range;

fn single_scope(range: Range<usize>) -> Vec<Range<usize>> {
    vec![range]
}

#[test]
fn bound_at_rows() {
    for (label, forms, name, at, expected) in [
        ("inside", vec![Form { names: vec!["a".into()], scopes: single_scope(2..8), call_site: false }], "a", 2, true),
        ("end", vec![Form { names: vec!["a".into()], scopes: single_scope(2..8), call_site: false }], "a", 8, false),
        ("before", vec![Form { names: vec!["a".into()], scopes: single_scope(2..8), call_site: false }], "a", 1, false),
        ("other name", vec![Form { names: vec!["a".into()], scopes: single_scope(2..8), call_site: false }], "b", 5, false),
        ("second scope", vec![Form { names: vec!["a".into()], scopes: vec![2..4, 7..10], call_site: false }], "a", 8, true),
        ("scope gap", vec![Form { names: vec!["a".into()], scopes: vec![2..4, 7..10], call_site: false }], "a", 5, false),
        ("outer binding", vec![
            Form { names: vec!["a".into()], scopes: single_scope(1..12), call_site: false },
            Form { names: vec!["b".into()], scopes: single_scope(4..8), call_site: false },
        ], "a", 5, true),
        ("empty", vec![], "a", 0, false),
        ("call site", vec![Form { names: vec!["a".into()], scopes: single_scope(0..12), call_site: true }], "a", 11, true),
    ] {
        assert_eq!(bound_at(&forms, name, at), expected, "{label}");
    }
}
