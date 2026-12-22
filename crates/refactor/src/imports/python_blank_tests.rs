// codechi:test zut
use super::python_blank::python_blank;

#[test]
fn python_blank_rows() {
    for (c, expected) in [(' ', true), ('\t', true), ('\n', true), ('\r', true), ('\\', true), ('a', false), (',', false)] {
        assert_eq!(python_blank(c), expected, "{c:?}");
    }
}
