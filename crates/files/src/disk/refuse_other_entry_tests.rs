// codechi:test zut
use super::refuse_other_entry::refuse_other_entry;
use super::{DiskEntry, EntryKind};
use crate::{FilesError, RefusedWhy};
use std::path::{Path, PathBuf};

#[test]
fn refuse_other_entry_cases() {
    for (kind, expected) in [
        (EntryKind::File, Ok(())),
        (EntryKind::Dir, Ok(())),
        (EntryKind::Symlink, Ok(())),
        (EntryKind::Other, Err((PathBuf::from("named"), String::from("is not a regular file"), RefusedWhy::NotRegularFile))),
    ] {
        let actual = refuse_other_entry(Path::new("named"), &DiskEntry { kind, mode: 0, len: 0 })
            .map_err(|error| match error {
                FilesError::Refused { path, reason, why } => (path, reason, why),
                other => panic!("{kind:?}: unexpected error: {other:?}"),
            });
        assert_eq!(actual, expected, "{kind:?}");
    }
}
