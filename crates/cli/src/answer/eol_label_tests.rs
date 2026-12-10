use super::eol_label;

#[test]
fn eol_label_names_the_same_ending() {
    let rows = [(files::Eol::Lf, edits::Eol::Lf), (files::Eol::Crlf, edits::Eol::Crlf)];
    for (eol, expected) in rows {
        assert_eq!(eol_label(eol), expected, "{eol:?}");
    }
}
