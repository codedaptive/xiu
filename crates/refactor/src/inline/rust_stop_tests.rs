// codechi:test zut
use super::rust_stop::rust_stop;

#[test]
fn rust_stop_rows() {
    for (tokens, expected) in [
        (vec![("x", 1), ("=", 1), ("y", 1), (";", 1)], 1),
        (vec![("(", 1), ("=", 2), (")", 1), (";", 1)], 3),
        (vec![("x", 1), ("}", 0), (";", 0)], 1),
        (vec![("x", 1), (",", 1), ("y", 1)], 3),
    ] {
        assert_eq!(rust_stop(&tokens, 0, 1, &["=", ";"]), expected, "{tokens:?}");
    }
}
