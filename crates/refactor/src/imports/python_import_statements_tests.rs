// codechi:test zit
use super::python_import_statements::python_import_statements;

#[test]
fn python_import_statements_rows() {
    for (text, expected) in [
        ("import a; import b", ["import a", " import b"]),
        ("import a; \\\nimport b", ["import a", "  import b"]),
        ("import a  # x \\\nimport b", ["import a  ", "import b"]),
    ] {
        assert_eq!(python_import_statements(text), expected, "{text:?}");
    }
}
