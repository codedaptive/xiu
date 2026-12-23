// codechi:test zut
use super::rust_code;

#[test]
fn rust_code_rows() {
    for (name, text, expected) in [
        ("line comment", "//use\nuse a;", "     \nuse a;"),
        ("block bytes", "/*é\nx*/use a;", "    \n   use a;"),
        ("literal bytes", "\"é\nuse\"; use a;", "   \n    ; use a;"),
    ] {
        assert_eq!(rust_code(text), expected, "{name}");
    }
}
