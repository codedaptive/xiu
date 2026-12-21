// codechi:test zut
//! Eol::as_str: each line ending's name in an answer.

use super::Eol;

#[test]
fn eol_as_str() {
    for (name, eol, expected) in [("lf", Eol::Lf, "lf"), ("crlf", Eol::Crlf, "crlf")] {
        assert_eq!(eol.as_str(), expected, "{name}");
    }
}
