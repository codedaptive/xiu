// codechi:test zut
use super::python_statement_body::python_statement_body;

#[test]
fn python_statement_body_rows() {
    for (statement, expected) in [
        ("  import a", "import a"),
        (" \\\nimport r", "import r"),
        (" \\\r\n  \\\n import r", "import r"),
        ("", ""),
        ("import a \\\nb", "import a \\\nb"),
        ("x", "x"),
    ] {
        assert_eq!(python_statement_body(statement), expected, "{statement:?}");
    }
}
