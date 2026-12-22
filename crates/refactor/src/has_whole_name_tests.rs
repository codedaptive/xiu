// codechi:test zut

use crate::has_whole_name::has_whole_name;

#[test]
fn has_whole_name_rows() {
    let rows = [
        ("whole word", "use a::receipt;", "receipt", true),
        ("inside a longer identifier", "use a::receipts;", "receipt", false),
        ("at the start", "receipt, other", "receipt", true),
        ("at the end", "import receipt", "receipt", true),
        ("underscore before", "my_receipt", "receipt", false),
        ("digit after", "receipt2", "receipt", false),
        ("a later whole occurrence", "receipts, receipt", "receipt", true),
        ("absent", "use a::ledger;", "receipt", false),
        ("em dash before, a non-ASCII byte joins the word", "a\u{2014}receipt", "receipt", false),
        ("empty word", "use a::receipt;", "", false),
        ("self-overlapping word after an identifier byte", "Xa.a.a", "a.a", true),
    ];
    for (row, text, word, expected) in rows {
        assert_eq!(has_whole_name(text.as_bytes(), word), expected, "row {row:?}");
    }
}
