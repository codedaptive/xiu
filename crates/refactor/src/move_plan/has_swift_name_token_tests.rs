use crate::has_swift_name_token;

#[test]
fn has_swift_name_token_rows() {
    let rows = [
        ("member secret", "b.secret", "secret", true),
        ("member tag", "b.tag", "tag", true),
        ("bare", "let a = sec", "sec", true),
        ("range endpoint", "1...sec", "sec", true),
        ("inside a longer identifier", "let secret = 1", "sec", false),
    ];
    for (row, text, name, expected) in rows {
        assert_eq!(has_swift_name_token(text, name), expected, "row {row:?}");
    }
}
