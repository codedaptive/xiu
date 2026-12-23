// codechi:test zut
use super::python_import;

#[test]
fn python_import_rows() {
    for (text, expected) in [
        ("from . import x", true),
        ("import os", true),
        ("import\tos", true),
        ("importlib", false),
        ("use crate::a;", false),
        ("from_x = 1", false),
    ] {
        assert_eq!(python_import(text), expected, "{text:?}");
    }
}
