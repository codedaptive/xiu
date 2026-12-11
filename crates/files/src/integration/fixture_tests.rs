use super::{row_tests::Row, scratch_dir_tests::ScratchDir};
use std::fs;
use std::path::PathBuf;

pub(super) struct Fixture {
    pub root: ScratchDir,
    pub outside: ScratchDir,
    pub path: PathBuf,
}

impl Fixture {
    pub fn new(row: &Row) -> Self {
        let root = ScratchDir::new();
        let outside = ScratchDir::new();
        fs::create_dir(root.path().join("in")).unwrap();
        fs::create_dir(root.path().join("out")).unwrap();
        (row.setup)(root.path(), outside.path());
        let path = if row.absolute { root.path().join(row.path) } else { PathBuf::from(row.path) };
        Self { root, outside, path }
    }
}

