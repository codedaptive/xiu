// codechi:test zut
// Tests for code_part.

use super::code_part::code_part;

#[test]
fn code_part_rows() {
    // Each row: name, the text, the comment marker, the expected code part.
    let rows = [
        ("rust comment", "use a::b; // receipt", "//", "use a::b; "),
        ("python comment", "from m import x  # receipt", "#", "from m import x  "),
        ("no comment", "use a::b;", "//", "use a::b;"),
        ("a comment only", "# receipt", "#", ""),
        ("one slash is not a rust comment", "use a::b; / x", "//", "use a::b; / x"),
    ];
    for (name, text, comment, expected) in rows {
        assert_eq!(code_part(text, comment), expected, "{name}");
    }
}
