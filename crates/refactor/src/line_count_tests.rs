// codechi:test zut
use crate::line_count;

#[test]
fn line_count_rows() {
    let mut failures = Vec::new();
    for (case, input, expected) in [
        ("empty input", "", 0),
        ("no newline", "a", 1),
        ("final newline", "a\n", 1),
        ("unterminated second line", "a\nb", 2),
        ("empty line", "\n", 1),
        ("empty second line", "a\n\n", 2),
        ("CRLF", "a\r\nb\r\n", 2),
    ] {
        let actual = line_count(input.as_bytes());
        if actual != expected {
            failures.push(format!("{case}: expected {expected}, got {actual}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
