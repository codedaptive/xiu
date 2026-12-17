// codechi:test rit
use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use edits::{apply_within, plan_edit_file, plan_write, Applied, BaseHash, EditFileRequest, TingClient, WriteRequest};
use files::FilesError;
use ting::{ChangedAnswer, ParseCheckAnswer, Part, RefusedPath, SymbolAnswer, TingError};

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

struct ScratchDir(PathBuf);

impl ScratchDir {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "xiu-edits-file-change-{}-{}",
            std::process::id(),
            NEXT_DIR.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for ScratchDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

struct FakeTing {
    answers_a: bool,
    changed_answer: Result<ChangedAnswer, TingError>,
    calls: RefCell<Vec<Vec<String>>>,
}

impl FakeTing {
    fn new(answers_a: bool, changed_answer: Result<ChangedAnswer, TingError>) -> Self {
        Self { answers_a, changed_answer, calls: RefCell::new(Vec::new()) }
    }
}

impl TingClient for FakeTing {
    fn answers(&self, part: Part) -> bool {
        part == Part::A && self.answers_a
    }

    fn symbol(&self, _repo: &Path, _id_or_name: &str) -> Result<SymbolAnswer, TingError> {
        Err(TingError::NotAvailable)
    }

    fn parse_check(&self, _repo: &Path, _path: &str, _content: &[u8]) -> Result<ParseCheckAnswer, TingError> {
        Ok(ParseCheckAnswer::Parses)
    }

    fn changed(&self, _repo: &Path, paths: &[&str]) -> Result<ChangedAnswer, TingError> {
        self.calls.borrow_mut().push(paths.iter().map(|path| (*path).to_owned()).collect());
        self.changed_answer.clone()
    }
}

fn accepted() -> Result<ChangedAnswer, TingError> {
    Ok(ChangedAnswer { accepted: vec!["a.txt".into()], refused: vec![] })
}

#[test]
fn edit_file_crlf_round_trip() {
    let dir = ScratchDir::new();
    let target = dir.0.join("a.txt");
    fs::write(&target, b"a\r\nb\r\n").unwrap();
    let ting = FakeTing::new(true, accepted());
    let request = EditFileRequest {
        path: "a.txt".into(), old_string: "b".into(), new_string: "B".into(),
        replace_all: false, base_hash: None, dry_run: false,
    };
    let current = files::read_current_at(&dir.0, Path::new("a.txt")).unwrap();
    let plan = plan_edit_file(&dir.0, "a.txt", &request, current.as_deref(), &ting).unwrap();
    let result = apply_within(&dir.0, None, &target, &plan, &ting).unwrap();
    assert_eq!(fs::read(&target).unwrap(), b"a\r\nB\r\n");
    assert_eq!(result, Applied { note: None, ting_told: true });
    assert_eq!(*ting.calls.borrow(), vec![vec!["a.txt".to_owned()]]);
}

#[derive(Clone, Copy)]
enum WriteCase { Create, Appeared, ChangedError, NoPartA, Refused }

fn check_write(case: WriteCase) {
    let dir = ScratchDir::new();
    let target = dir.0.join("a.txt");
    let answer = match case {
        WriteCase::ChangedError => Err(TingError::NotAvailable),
        WriteCase::Refused => Ok(ChangedAnswer {
            accepted: vec![],
            refused: vec![RefusedPath { path: "a.txt".into(), reason: "outside the index".into() }],
        }),
        _ => accepted(),
    };
    let ting = FakeTing::new(!matches!(case, WriteCase::NoPartA), answer);
    let request = WriteRequest {
        path: "a.txt".into(), content: "new content\n".into(),
        base_hash: Some(BaseHash::Absent), dry_run: false,
    };
    let current = files::read_current_at(&dir.0, Path::new("a.txt")).unwrap();
    let plan = plan_write(&dir.0, "a.txt", &request, current.as_deref(), &ting).unwrap();
    assert!(plan.create);
    if matches!(case, WriteCase::NoPartA) {
        assert_eq!(plan.note.as_deref(), Some("the parse check was not run: Code Chi Ting does not answer part A"));
    }
    if matches!(case, WriteCase::Appeared) {
        fs::write(&target, b"appeared").unwrap();
        assert!(matches!(apply_within(&dir.0, None, &target, &plan, &ting), Err(FilesError::Exists { .. })));
        assert_eq!(fs::read(&target).unwrap(), b"appeared");
        assert!(ting.calls.borrow().is_empty());
        return;
    }
    let result = apply_within(&dir.0, None, &target, &plan, &ting).unwrap();
    assert_eq!(fs::read(&target).unwrap(), b"new content\n");
    let (note, told, calls) = match case {
        WriteCase::Create => (None, true, vec![vec!["a.txt".to_owned()]]),
        WriteCase::ChangedError => (Some("Code Chi Ting was not told of the change: Code Chi Ting is not available"), false, vec![vec!["a.txt".to_owned()]]),
        WriteCase::NoPartA => (Some("the parse check was not run: Code Chi Ting does not answer part A; Code Chi Ting was not told of the change: Code Chi Ting does not answer part A"), false, vec![]),
        WriteCase::Refused => (Some("Code Chi Ting was not told of the change: Ting refused a.txt: outside the index"), false, vec![vec!["a.txt".to_owned()]]),
        WriteCase::Appeared => unreachable!(),
    };
    assert_eq!(result, Applied { note: note.map(str::to_owned), ting_told: told });
    assert_eq!(*ting.calls.borrow(), calls);
}

macro_rules! write_cases {
    ($($name:ident: $case:ident),+ $(,)?) => {
        $(#[test] fn $name() { check_write(WriteCase::$case); })+
    };
}

write_cases! {
    apply_create: Create,
    apply_create_when_file_appeared: Appeared,
    apply_changed_error: ChangedError,
    apply_without_part_a: NoPartA,
    apply_changed_refused: Refused,
}

#[cfg(unix)]
#[test]
fn apply_within_refuses_outside_walls() {
    let dir = ScratchDir::new();
    let target = dir.0.join("outside.txt");
    let ting = FakeTing::new(true, accepted());
    let request = WriteRequest {
        path: "outside.txt".into(), content: "new content\n".into(),
        base_hash: Some(BaseHash::Absent), dry_run: false,
    };
    let plan = plan_write(&dir.0, "outside.txt", &request, None, &ting).unwrap();
    assert!(matches!(
        apply_within(&dir.0, Some("crates/edits"), &target, &plan, &ting),
        Err(FilesError::Refused { path, reason })
            if path == target && reason == "outside the zone walls: outside.txt"
    ));
    assert!(!target.exists());
    assert!(ting.calls.borrow().is_empty());
}

#[cfg(unix)]
#[test]
fn apply_refuses_link_outside_root() {
    let dir = ScratchDir::new();
    let other = ScratchDir::new();
    let original = other.0.join("other.txt");
    let target = dir.0.join("link.txt");
    fs::write(&original, b"original bytes").unwrap();
    std::os::unix::fs::symlink(&original, &target).unwrap();
    let ting = FakeTing::new(true, accepted());
    let request = WriteRequest {
        path: "link.txt".into(), content: "new content\n".into(),
        base_hash: None, dry_run: false,
    };
    let plan = plan_write(&dir.0, "link.txt", &request, Some(b"original bytes"), &ting).unwrap();
    assert!(matches!(
        apply_within(&dir.0, None, &target, &plan, &ting),
        Err(FilesError::Refused { path, reason })
            if path == target && reason == "outside the repository root: link.txt"
    ));
    assert_eq!(fs::read(&original).unwrap(), b"original bytes");
    assert!(fs::symlink_metadata(&target).unwrap().file_type().is_symlink());
    assert!(ting.calls.borrow().is_empty());
}
