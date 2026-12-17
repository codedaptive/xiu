// codechi:test zut
use super::rust_candidate::rust_candidate;

#[test]
fn rust_candidate_rows() {
    for (word, expected) in [
        ("drop", true), ("String", true), ("len", true), ("STEP", true), ("T", true),
        ("mut", false), ("ref", false), ("self", false), ("_", false), ("Some", false),
        ("None", false), ("Ok", false), ("Err", false), ("true", false),
    ] {
        assert_eq!(rust_candidate(&[(word, 0)], 0, 0), expected, "{word}");
    }
    assert!(!rust_candidate(&[("x", 1), (":", 1)], 0, 0));
}
