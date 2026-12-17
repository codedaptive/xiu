// codechi:test zut
// tests for has_word.rs

use super::has_word::has_word;

#[test]
fn has_word_rows() {
    // Each row: the row's name, the text, the word, whether the word is there as a whole word.
    let rows = [
        ("whole word", "use a::receipt;", "receipt", true),
        ("inside a longer identifier", "use a::receipts;", "receipt", false),
        ("at the start", "receipt, other", "receipt", true),
        ("at the end", "import receipt", "receipt", true),
        ("underscore before", "my_receipt", "receipt", false),
        ("digit after", "receipt2", "receipt", false),
        ("a later whole occurrence", "receipts, receipt", "receipt", true),
        ("absent", "use a::ledger;", "receipt", false),
    ];
    for (row, text, word, expected) in rows {
        assert_eq!(has_word(text, word), expected, "row {row:?}");
    }
}
