use super::scratch_dir_tests::ScratchDir;
use crate::{FilesError, TargetOp};
use std::collections::BTreeMap;
use std::fs;
#[cfg(unix)]
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug)]
pub(super) enum Answer {
    Ok,
    RefusedPrefix(&'static str),
    RefusedExact(&'static str),
    FormOnlyExists,
    FormOnlyMissing,
}

pub(super) struct Row {
    pub name: &'static str,
    pub setup: fn(&Path, &Path),
    pub path: &'static str,
    pub absolute: bool,
    pub walls: Option<&'static str>,
    pub answers: [Answer; 3],
}

const WALLS: Answer = Answer::RefusedPrefix("outside the zone walls: ");
const FOLDER: Answer = Answer::RefusedPrefix("is under a dangling symlink");
const DANGLING: Answer = Answer::RefusedPrefix("is a dangling symlink");

pub(super) fn rows() -> Vec<Row> {
    use Answer::*;
    vec![
        Row { name: "plain file inside walls", setup: |root, _| { fs::write(root.join("in/plain"), b"old").unwrap(); }, path: "in/plain", absolute: true, walls: Some("in"), answers: [Ok, FormOnlyExists, Ok] },
        Row { name: "new file inside walls", setup: |_, _| {}, path: "in/new", absolute: false, walls: Some("in"), answers: [Ok, Ok, FormOnlyMissing] },
        #[cfg(unix)]
        Row { name: "link inside root", setup: |root, _| { fs::write(root.join("in/target"), b"old").unwrap(); symlink(root.join("in/target"), root.join("in/link")).unwrap(); }, path: "in/link", absolute: false, walls: None, answers: [Ok, FormOnlyExists, Ok] },
        #[cfg(unix)]
        Row { name: "link outside root", setup: |root, outside| { fs::write(outside.join("target"), b"old").unwrap(); symlink(outside.join("target"), root.join("in/link")).unwrap(); }, path: "in/link", absolute: false, walls: None, answers: [RefusedExact("outside the repository root: in/link"), RefusedExact("outside the repository root: in/link"), Ok] },
        #[cfg(unix)]
        Row { name: "link target outside walls", setup: |root, _| { fs::write(root.join("out/target"), b"old").unwrap(); symlink(root.join("out/target"), root.join("in/link")).unwrap(); }, path: "in/link", absolute: false, walls: Some("in"), answers: [WALLS, WALLS, Ok] },
        #[cfg(unix)]
        Row { name: "link outside walls", setup: |root, _| { fs::write(root.join("in/target"), b"old").unwrap(); symlink(root.join("in/target"), root.join("out/link")).unwrap(); }, path: "out/link", absolute: false, walls: Some("in"), answers: [WALLS, WALLS, WALLS] },
        #[cfg(unix)]
        Row { name: "folder link out of walls", setup: |root, _| { symlink(root.join("out"), root.join("in/dir")).unwrap(); }, path: "in/dir/new", absolute: false, walls: Some("in"), answers: [WALLS, WALLS, WALLS] },
        #[cfg(unix)]
        Row { name: "dangling folder link", setup: |root, _| { symlink(root.join("in/nowhere"), root.join("in/gone")).unwrap(); }, path: "in/gone/new", absolute: false, walls: None, answers: [FOLDER, FOLDER, FOLDER] },
        Row { name: "path outside walls", setup: |_, _| {}, path: "out/new", absolute: false, walls: Some("in"), answers: [WALLS, WALLS, WALLS] },
        #[cfg(unix)]
        Row { name: "parent outside root", setup: |root, outside| { symlink(outside, root.join("sub")).unwrap(); }, path: "sub/new", absolute: false, walls: None, answers: [RefusedExact("outside the repository root: sub/new"), RefusedExact("outside the repository root: sub/new"), RefusedExact("outside the repository root: sub/new")] },
        #[cfg(unix)]
        Row { name: "dangling final link", setup: |root, _| { symlink(root.join("in/missing"), root.join("in/link")).unwrap(); }, path: "in/link", absolute: false, walls: None, answers: [DANGLING, DANGLING, Ok] },
        Row { name: "missing path without walls", setup: |_, _| {}, path: "in/missing", absolute: false, walls: None, answers: [Ok, Ok, FormOnlyMissing] },
    ]
}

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

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Shape { Ok, Refused(String), Exists, Missing }

pub(super) fn assert_answer(
    result: Result<(), FilesError>, answer: Answer, check: bool, path: &Path, name: &str, op: TargetOp,
) -> Shape {
    let shape = match result {
        Ok(()) => Shape::Ok,
        Err(FilesError::Refused { path: actual, reason }) => {
            assert_eq!(actual, path, "{name} {op:?}: refusal path");
            Shape::Refused(reason)
        }
        Err(FilesError::Exists { path: actual }) => {
            assert_eq!(actual, path, "{name} {op:?}: exists path");
            Shape::Exists
        }
        Err(FilesError::Missing { path: actual }) => {
            assert_eq!(actual, path, "{name} {op:?}: missing path");
            Shape::Missing
        }
        other => panic!("{name} {op:?}: unexpected result {other:?}"),
    };
    let matches = match (answer, &shape) {
        (Answer::Ok, Shape::Ok) => true,
        (Answer::FormOnlyExists | Answer::FormOnlyMissing, Shape::Ok) if check => true,
        (Answer::FormOnlyExists, Shape::Exists) | (Answer::FormOnlyMissing, Shape::Missing) if !check => true,
        (Answer::RefusedPrefix(prefix), Shape::Refused(reason)) => reason.starts_with(prefix),
        (Answer::RefusedExact(expected), Shape::Refused(reason)) => reason == expected,
        _ => false,
    };
    assert!(matches, "{name} {op:?}: expected {answer:?}, got {shape:?}");
    shape
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Entry { Directory, File(Vec<u8>), Link(PathBuf) }
pub(super) type Snapshot = BTreeMap<(u8, PathBuf), Entry>;

pub(super) fn snapshot(fixture: &Fixture) -> Snapshot {
    fn visit(tree: u8, root: &Path, path: &Path, entries: &mut Snapshot) {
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
    let mut entries = Snapshot::new();
    visit(0, fixture.root.path(), fixture.root.path(), &mut entries);
    visit(1, fixture.outside.path(), fixture.outside.path(), &mut entries);
    entries
}
