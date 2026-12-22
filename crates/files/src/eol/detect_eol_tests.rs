// codechi:test zut
use super::{detect_eol, Eol};

#[test]
fn detect_eol_first_break() {
    let cases = [
        ("initial lf", "\n\r\n", Eol::Lf),
        ("initial crlf", "\r\n\n", Eol::Crlf),
        ("crlf first", "a\r\nb\n", Eol::Crlf),
        ("lf first", "a\nb\r\n", Eol::Lf),
        ("lone cr is no break", "a\rb\n", Eol::Lf),
        ("no break", "a\rb", Eol::Lf),
        ("empty", "", Eol::Lf),
    ];
    for (name, text, expected) in cases {
        assert_eq!(detect_eol(text), expected, "{name}");
    }
}
