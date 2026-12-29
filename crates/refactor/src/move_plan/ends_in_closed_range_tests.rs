use super::{ends_in_closed_range::ends_in_closed_range, swift_tokens::swift_tokens};

#[test]
fn has_swift_whole_name_ends_in_closed_range_rows() {
    let rows = [
        ("closed range operator", "1...", true),
        ("space after the first dot", "1. ..", false),
        ("space after the second dot", "1.. .", false),
        ("block comment between dots", "1../**/.", false),
        ("newline between dots", "1..\n.", false),
        ("half-open range operator", "1..<", false),
        ("two dots", "..", false),
        ("operator is not last", "...a", false),
        ("empty", "", false),
    ];
    for (row, text, expected) in rows {
        assert_eq!(ends_in_closed_range(&swift_tokens(text)), expected, "row {row:?}");
    }
}
