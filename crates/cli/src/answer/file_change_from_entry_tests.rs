use super::FileChange;
use edits::{Eol, FileEntry, LinesChanged};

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
            FileChange {
                path: "src/a.rs".to_string(),
                old_hash: Some("h0".to_string()),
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
            FileChange {
                path: "new.txt".to_string(),
                old_hash: None,
                new_hash: Some("h2".to_string()),
                lines_changed: LinesChanged(None),
                eol: Some(Eol::Lf),
            },
        ),
    ];
    for (entry, expected) in rows {
        assert_eq!(FileChange::from(entry.clone()), expected, "{entry:?}");
    }
}
