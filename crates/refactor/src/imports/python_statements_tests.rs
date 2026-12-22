// codechi:test zit
use super::python_statements::python_statements;

#[test]
fn python_statements_rows() {
    for (name, line, expected) in [
        ("plain split", "import a; import r", vec!["import a", " import r"]),
        ("semicolon in a string", "x = ';'; import r", vec!["x = ';'", " import r"]),
        ("comment stops the scan", "import a # b; import r", vec!["import a "]),
        ("unclosed string", "import a; x = 'b; c", vec!["import a", " x = 'b; c"]),
        ("trailing semicolon", "import os;", vec!["import os", ""]),
    ] {
        assert_eq!(python_statements(line), expected, "{name}");
    }
}
