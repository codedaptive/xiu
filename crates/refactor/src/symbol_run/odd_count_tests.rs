// codechi:test zut
use super::odd_count;

#[test]
fn odd_count_rows() {
    for (line, delimiter, want) in [
        ("", "`", false),
        ("a`b", "`", true),
        ("`a`", "`", false),
        ("```", "`", true),
        ("x \"\"\" y", "\"\"\"", true),
        ("\"\"\"a\"\"\"", "\"\"\"", false),
        ("\"\"\"\"\"\"", "\"\"\"", false),
    ] {
        assert_eq!(odd_count(line, delimiter), want, "{line:?} with {delimiter:?}");
    }
}
