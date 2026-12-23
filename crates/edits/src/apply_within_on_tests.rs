// codechi:test zut
use crate::{apply_within_on, plan_edit_file, plan_write, Applied, BaseHash, EditFileRequest, WriteRequest};
use files::{Disk, EntryKind, FilesError, MemoryDisk};
use std::path::Path;
use ting::{ChangedAnswer, FakeTing, RefusedPath, TingError};

enum Request { Write(Option<BaseHash>), EditFile }
enum Expect { Applied(&'static [u8], Option<&'static str>, bool), Exists, Refused(&'static str, bool) }
struct Row {
    name: &'static str, path: &'static str, walls: Option<&'static str>,
    setup: fn(&MemoryDisk, &Path), request: Request, ting: FakeTing,
    plan_note: Option<&'static str>, appear: Option<&'static [u8]>, expect: Expect, calls: bool,
}
fn row(name: &'static str) -> Row {
    Row {
        name, path: "a.txt", walls: None, setup: |_, _| {}, request: Request::Write(Some(BaseHash::Absent)),
        ting: FakeTing::default(), plan_note: None, appear: None,
        expect: Expect::Applied(b"new content\n", None, true), calls: true,
    }
}

fn check_result(disk: &MemoryDisk, target: &Path, relative: &Path, other: &Path, expect: Expect, result: Result<Applied, FilesError>, name: &str) {
    match (expect, result) {
        (Expect::Applied(bytes, note, told), Ok(applied)) => {
            assert_eq!(disk.read(target).unwrap(), bytes, "{name}");
            assert_eq!(applied, Applied { note: note.map(str::to_owned), ting_told: told }, "{name}");
        }
        (Expect::Exists, Err(FilesError::Exists { .. })) => assert_eq!(disk.read(target).unwrap(), b"appeared", "{name}"),
        (Expect::Refused(reason, link), Err(FilesError::Refused { path, reason: actual, .. })) => {
            assert_eq!(path, relative, "{name}");
            assert_eq!(actual, reason, "{name}");
            if link {
                assert_eq!(disk.symlink_metadata(target).unwrap().kind, EntryKind::Symlink, "{name}");
                assert_eq!(disk.read_link(target).unwrap(), other, "{name}");
                assert_eq!(disk.read(other).unwrap(), b"original bytes", "{name}");
            }
        }
        (_, actual) => panic!("{name}: unexpected result {actual:?}"),
    }
}

#[test]
fn applies_planned_write_on_disk() {
    let parse_note = "the parse check was not run: Code Chi Ting does not answer part A";
    for Row { name, path, walls, setup, request, ting, plan_note, appear, expect, calls } in [
        row("create"),
        Row { appear: Some(b"appeared"), expect: Expect::Exists, calls: false, ..row("appeared") },
        Row { ting: FakeTing { change: Some(Err(TingError::NotAvailable)), ..Default::default() },
            expect: Expect::Applied(b"new content\n", Some("Code Chi Ting was not told of the change: Code Chi Ting is not available"), false), ..row("changed error") },
        Row { ting: FakeTing { unavailable: true, ..Default::default() }, plan_note: Some(parse_note), calls: false,
            expect: Expect::Applied(b"new content\n", Some("the parse check was not run: Code Chi Ting does not answer part A; Code Chi Ting was not told of the change: Code Chi Ting does not answer part A"), false), ..row("no part A") },
        Row { ting: FakeTing { change: Some(Ok(ChangedAnswer { accepted: vec![], refused: vec![RefusedPath { path: "a.txt".into(), reason: "outside the index".into() }] })), ..Default::default() },
            expect: Expect::Applied(b"new content\n", Some("Code Chi Ting was not told of the change: Ting refused a.txt: outside the index"), false), ..row("refused") },
        Row { path: "outside.txt", walls: Some("crates/edits"), expect: Expect::Refused("outside the zone walls: outside.txt", false), calls: false, ..row("outside walls") },
        Row { path: "link.txt", request: Request::Write(None), calls: false,
            setup: |disk, target| { disk.create_dir(Path::new("/other")).unwrap(); disk.write_new(Path::new("/other/other.txt"), b"original bytes").unwrap(); disk.symlink(Path::new("/other/other.txt"), target).unwrap(); },
            expect: Expect::Refused("outside the repository root: link.txt", true), ..row("link outside root") },
        Row { setup: |disk, target| disk.write_new(target, b"a\r\nb\r\n").unwrap(), request: Request::EditFile,
            expect: Expect::Applied(b"a\r\nB\r\n", None, true), ..row("crlf") },
    ] {
        let disk = MemoryDisk::new();
        let repo = Path::new("/repo");
        disk.create_dir(repo).unwrap();
        let target = repo.join(path);
        let other = Path::new("/other/other.txt");
        setup(&disk, &target);
        let current = disk.read(&target).ok();
        let plan = match request {
            Request::EditFile => plan_edit_file(repo, path, &EditFileRequest {
                path: path.into(), old_string: "b".into(), new_string: "B".into(), replace_all: false, base_hash: None, dry_run: false,
            }, current.as_deref(), &ting).unwrap(),
            Request::Write(base_hash) => plan_write(repo, path, &WriteRequest {
                path: path.into(), content: "new content\n".into(), base_hash, dry_run: false,
            }, current.as_deref(), &ting).unwrap(),
        };
        if let Some(note) = plan_note { assert_eq!(plan.note.as_deref(), Some(note), "{name}"); }
        if let Some(bytes) = appear { disk.write_new(&target, bytes).unwrap(); }
        let before = (disk.symlink_metadata(&target).ok(), disk.read(&target).ok());
        let other_before = (disk.symlink_metadata(other).ok(), disk.read(other).ok());
        let result = apply_within_on(&disk, repo, walls, Path::new(path), &plan, &ting);
        if result.is_err() {
            assert_eq!((disk.symlink_metadata(&target).ok(), disk.read(&target).ok()), before, "{name}");
            assert_eq!((disk.symlink_metadata(other).ok(), disk.read(other).ok()), other_before, "{name}");
        }
        check_result(&disk, &target, Path::new(path), other, expect, result, name);
        assert_eq!(*ting.changed.borrow(), if calls { vec![vec!["a.txt".to_owned()]] } else { vec![] }, "{name}");
    }
}
