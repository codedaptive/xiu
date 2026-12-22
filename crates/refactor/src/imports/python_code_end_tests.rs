// codechi:test zut
use super::python_code_end::python_code_end;

#[test]
fn python_code_end_rows() {
    for (line, expected) in [
        ("a  # c", 3),
        ("x = '#'", 7),
        ("", 0),
        ("plain", 5),
        ("a # c\r", 2),
        ("x = '#", 6),
    ] {
        assert_eq!(python_code_end(line), expected, "{line:?}");
    }
}
