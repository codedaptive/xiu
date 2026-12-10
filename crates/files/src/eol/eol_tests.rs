//! Eol's names in an answer: as_str, and its JSON form both ways.

use super::Eol;

#[test]
fn eol_as_str() {
    for (name, eol, expected) in [("lf", Eol::Lf, "lf"), ("crlf", Eol::Crlf, "crlf")] {
        assert_eq!(eol.as_str(), expected, "{name}");
    }
}

#[test]
fn eol_json_round_trip() {
    for (name, eol, json) in [("lf", Eol::Lf, "\"lf\""), ("crlf", Eol::Crlf, "\"crlf\"")] {
        assert_eq!(serde_json::to_string(&eol).unwrap(), json, "{name}: serialise");
        assert_eq!(serde_json::from_str::<Eol>(json).unwrap(), eol, "{name}: deserialise");
    }
}
