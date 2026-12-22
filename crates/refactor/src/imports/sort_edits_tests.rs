// codechi:test zut
// tests for sort_edits.rs

use super::sort_edits::sort_edits;
use crate::ImportEdit;

fn insert(line: usize, text: &str) -> ImportEdit {
    ImportEdit::InsertAfter { line, text: text.to_string() }
}

fn replace(line: usize, text: &str) -> ImportEdit {
    ImportEdit::Replace { line, text: text.to_string() }
}

#[test]
fn sort_edits_rows() {
    let mut edits = vec![
        insert(3, "a"),
        ImportEdit::Delete { line: 5 },
        insert(1, "b"),
        replace(3, "c"),
        insert(3, "d"),
        ImportEdit::Delete { line: 1 },
    ];
    sort_edits(&mut edits);
    let expected = vec![
        ImportEdit::Delete { line: 1 },
        insert(1, "b"),
        replace(3, "c"),
        insert(3, "a"),
        insert(3, "d"),
        ImportEdit::Delete { line: 5 },
    ];
    assert_eq!(edits, expected);
}
