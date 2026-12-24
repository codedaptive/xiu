// codechi:test zut
use crate::same_lines;

#[test]
fn same_lines_rows() {
    let mut failures = Vec::new();
    for (case, original, first, last, shifted, start, end, expected) in [
        ("different positions", "x\na\n", 2, 2, "a\n", 1, 1, true),
        ("second differs", "a\nb", 1, 2, "a\nc", 1, 2, false),
        ("different counts", "a\nb", 1, 2, "a\nb", 1, 1, false),
        ("carriage return", "a\r\n", 1, 1, "a\n", 1, 1, false),
        ("zero first", "a", 0, 0, "a", 1, 1, false),
        ("zero start", "a", 1, 1, "a", 0, 0, false),
        ("past shifted", "a\nb", 1, 2, "a\n", 1, 2, false),
        ("past original", "a\n", 1, 2, "a\nb", 1, 2, false),
        ("reversed shifted", "a\nb", 1, 1, "a\nb", 2, 1, false),
        ("reversed original", "a\nb", 2, 1, "a\nb", 1, 1, false),
        ("final newline", "a", 1, 1, "a\n", 1, 1, true),
    ] {
        if same_lines(original.as_bytes(), first, last, shifted.as_bytes(), start, end) != expected {
            failures.push(format!("{case}: expected {expected}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
