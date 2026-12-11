use super::{entry_tests::Entry, fixture_tests::Fixture};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

pub(super) fn snapshot(fixture: &Fixture) -> BTreeMap<(u8, PathBuf), Entry> {
    fn visit(tree: u8, root: &Path, path: &Path, entries: &mut BTreeMap<(u8, PathBuf), Entry>) {
        let metadata = fs::symlink_metadata(path).unwrap();
        let entry = if metadata.file_type().is_symlink() {
            Entry::Link(fs::read_link(path).unwrap())
        } else if metadata.is_dir() {
            Entry::Directory
        } else {
            Entry::File(fs::read(path).unwrap())
        };
        entries.insert((tree, path.strip_prefix(root).unwrap().to_path_buf()), entry);
        if metadata.is_dir() {
            for child in fs::read_dir(path).unwrap() {
                visit(tree, root, &child.unwrap().path(), entries);
            }
        }
    }
    let mut entries = BTreeMap::new();
    visit(0, fixture.root.path(), fixture.root.path(), &mut entries);
    visit(1, fixture.outside.path(), fixture.outside.path(), &mut entries);
    entries
}
