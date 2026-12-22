// codechi:test zut
use super::python_from_rest::python_from_rest;

#[test]
fn python_from_rest_rows() {
    for (code, expected) in [
        ("from m import x", Some(" m import x")),
        ("from.x import y", Some(".x import y")),
        ("fromage import x", None),
        ("import m", None),
        ("from", None),
    ] {
        assert_eq!(python_from_rest(code), expected, "{code}");
    }
}
