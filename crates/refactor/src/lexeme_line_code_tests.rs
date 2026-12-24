// codechi:test zut
use crate::language::Language::{Go, TypeScript};
use crate::lexeme_line_code::lexeme_line_code;

#[test]
fn lexeme_line_code_rows() {
    for (line, language, expected) in [
        ("/* a /* b */ x", Go, Some("x")),
        ("`//` // tail", Go, Some("`//`")),
        ("end */", Go, None),
        ("f() // c", TypeScript, Some("f()")),
        ("a /* c */ b", TypeScript, Some("a  b")),
        (" */ x", TypeScript, None),
        ("/* a", TypeScript, None),
    ] {
        assert_eq!(lexeme_line_code(line, language).as_deref(), expected, "{language:?}: {line}");
    }
}
