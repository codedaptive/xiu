// codechi:test zut
use super::python_logical_lines::python_logical_lines;

#[test]
fn python_logical_lines_rows() {
    for (name, text, expected) in [
        ("plain", "import a", vec!["import a"]),
        ("continued keyword", "from\\\npkg.old import receipt", vec!["from pkg.old import receipt"]),
        ("indented glob", "from pkg.old import \\\n    *", vec!["from pkg.old import      *"]),
        (
            "backslash in comment",
            "import a  # x \\\nfrom pkg.old import *",
            vec!["import a  # x \\", "from pkg.old import *"],
        ),
        ("quoted hash", "x = '#'\\\ny", vec!["x = '#' y"]),
        ("CRLF", "a\r\nb", vec!["a", "b"]),
        ("parentheses", "from m import (\n    a,\n)", vec!["from m import (", "    a,", ")"]),
        ("chained", "import a, \\\n    b \\\n    , c", vec!["import a,      b      , c"]),
    ] {
        assert_eq!(python_logical_lines(text), expected, "{name}");
    }
}
