use crate::Eol;

#[test]
fn eol_serialises_lowercase() {
    for (eol, want) in [(Eol::Lf, "lf"), (Eol::Crlf, "crlf")] {
        assert_eq!(serde_json::to_value(eol).unwrap(), want, "{eol:?}");
    }
}
