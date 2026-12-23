// codechi:test zut
use super::{file_change_from_entry, FileChange};
use edits::{FileEntry, LinesChanged};
use files::Eol;

#[test]
fn file_change_from_entry_carries_every_field_with_the_eol_known() {
    let rows = [
        (
            FileEntry {
                path: "src/a.rs".to_string(),
                old_hash: Some("h0".to_string()),
                new_hash: Some("h1".to_string()),
                lines_changed: LinesChanged(Some((3, 7))),
                eol: Eol::Crlf,
            },
            120,
            FileChange {
                path: "src/a.rs".to_string(),
                old_hash: Some("h0".to_string()),
                old_chars: 120,
                new_hash: Some("h1".to_string()),
                lines_changed: LinesChanged(Some((3, 7))),
                eol: Some(Eol::Crlf),
            },
        ),
        (
            FileEntry {
                path: "new.txt".to_string(),
                old_hash: None,
                new_hash: Some("h2".to_string()),
                lines_changed: LinesChanged(None),
                eol: Eol::Lf,
            },
            0,
            FileChange {
                path: "new.txt".to_string(),
                old_hash: None,
                old_chars: 0,
                new_hash: Some("h2".to_string()),
                lines_changed: LinesChanged(None),
                eol: Some(Eol::Lf),
            },
        ),
    ];
    for (entry, old_chars, expected) in rows {
        assert_eq!(file_change_from_entry(entry.clone(), old_chars), expected, "{entry:?}");
    }
}
