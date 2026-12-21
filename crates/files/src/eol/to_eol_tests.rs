// codechi:test zut
//! to_eol on mixed endings and lone CRs, and that converting twice gives the same text as once.

use super::{to_eol, Eol};

#[test]
fn to_eol_converts_every_ending() {
    let cases = [
        ("mixed to lf", "a\r\nb\nc", Eol::Lf, "a\nb\nc"),
        ("mixed to crlf", "a\r\nb\nc", Eol::Crlf, "a\r\nb\r\nc"),
        ("lone cr to lf", "a\rb\r\n", Eol::Lf, "a\rb\n"),
        ("lone cr to crlf", "a\rb\r\r\n", Eol::Crlf, "a\rb\r\r\n"),
        ("trailing cr", "a\nb\r", Eol::Crlf, "a\r\nb\r"),
        ("no break", "abc", Eol::Crlf, "abc"),
        ("empty", "", Eol::Lf, ""),
    ];
    for (name, text, eol, expected) in cases {
        assert_eq!(to_eol(text, eol), expected, "{name}");
        assert_eq!(to_eol(expected, eol), expected, "{name}: twice");
    }
}
