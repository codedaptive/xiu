// codechi:test zut

use crate::has_whole_name::has_whole_name;

#[test]
fn has_whole_name_rows() {
    let rows = [
        ("whole word", "use a::receipt;", "receipt", false, true),
        ("inside a longer identifier", "use a::receipts;", "receipt", false, false),
        ("at the start", "receipt, other", "receipt", false, true),
        ("at the end", "import receipt", "receipt", false, true),
        ("underscore before", "my_receipt", "receipt", false, false),
        ("digit after", "receipt2", "receipt", false, false),
        ("a later whole occurrence", "receipts, receipt", "receipt", false, true),
        ("absent", "use a::ledger;", "receipt", false, false),
        ("em dash before, a non-ASCII byte joins the word", "a\u{2014}receipt", "receipt", false, false),
        ("empty word", "use a::receipt;", "", false, false),
        ("self-overlapping word after an identifier byte", "Xa.a.a", "a.a", false, true),
        ("dollar joins", "$x", "x", true, false),
        ("dollar separates", "$x", "x", false, true),
    ];
    for (row, text, word, dollar, expected) in rows {
        assert_eq!(has_whole_name(text.as_bytes(), word, dollar), expected, "row {row:?}");
    }
}
