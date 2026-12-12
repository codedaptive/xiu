use std::cell::{Cell, RefCell};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use edits::{apply_within, plan_edit_symbol, plan_edit_symbol_within, Applied, EditSymbolRefusal, EditSymbolRequest, Outcome, TingClient};
use ting::{ChangedAnswer, FoundSymbol, ParseCheckAnswer, Part, SymbolAnswer, SymbolPlace, TingError};

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);
const DISK: &[u8] = b"fn a() {\r\n    1\r\n}\r\n";

#[cfg(unix)]
fn lock(path: &Path) {
    use std::io::Write;
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(0o000)).unwrap();
    match fs::read(path) {
        Ok(_) => {
            let _ = writeln!(std::io::stderr(), "running as root: the permission lock does not hold, so the never-read rows check only the outcome");
        }
        Err(error) => assert_eq!(error.kind(), std::io::ErrorKind::PermissionDenied),
    }
}

#[cfg(unix)]
fn unlock(path: &Path) {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(0o644)).unwrap();
}

struct ScratchDir(PathBuf);

impl ScratchDir {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "xiu-edits-edit-symbol-{}-{}",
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
    answer: SymbolAnswer,
    calls: RefCell<Vec<Vec<String>>>,
    parse_checks: Cell<u32>,
}

impl TingClient for FakeTing {
    fn answers(&self, part: Part) -> bool {
        part == Part::A
    }

    fn symbol(&self, _repo: &Path, _id_or_name: &str) -> Result<SymbolAnswer, TingError> {
        Ok(self.answer.clone())
    }

    fn parse_check(&self, _repo: &Path, _path: &str, _content: &[u8]) -> Result<ParseCheckAnswer, TingError> {
        self.parse_checks.set(self.parse_checks.get() + 1);
        Ok(ParseCheckAnswer::Parses)
    }

    fn changed(&self, _repo: &Path, paths: &[&str]) -> Result<ChangedAnswer, TingError> {
        let paths: Vec<String> = paths.iter().map(|path| (*path).to_owned()).collect();
        self.calls.borrow_mut().push(paths.clone());
        Ok(ChangedAnswer { accepted: paths, refused: vec![] })
    }
}

#[derive(Clone, Copy)]
enum Case { RoundTrip, Stale, Directory, OutsideWalls, #[cfg(unix)] LinkOutOfRoot }

fn check_edit_symbol(case: Case) {
    let dir = ScratchDir::new();
    #[cfg(unix)]
    let outside = ScratchDir::new();
    #[cfg(unix)]
    if matches!(case, Case::LinkOutOfRoot) {
        fs::write(outside.0.join("a.rs"), DISK).unwrap();
        std::os::unix::fs::symlink(&outside.0, dir.0.join("src")).unwrap();
    } else {
        fs::create_dir(dir.0.join("src")).unwrap();
    }
    #[cfg(not(unix))]
    fs::create_dir(dir.0.join("src")).unwrap();
    let target = dir.0.join("src/a.rs");
    match case {
        Case::Directory => fs::create_dir(&target).unwrap(),
        #[cfg(unix)]
        Case::LinkOutOfRoot => (),
        _ => fs::write(&target, DISK).unwrap(),
    }
    let disk_hash = files::hash_bytes(DISK);
    let ting_hash = if matches!(case, Case::Stale) { files::hash_bytes(b"old") } else { disk_hash.clone() };
    let ting = FakeTing {
        answer: SymbolAnswer::Found(FoundSymbol {
            place: SymbolPlace {
                id: "src/a.rs::a".into(), name: "a".into(), kind: "function".into(),
                file: "src/a.rs".into(), start_line: 1, end_line: 3,
                start_byte: 0, end_byte: 18, hash: ting_hash.clone(),
            },
            source: "fn a() {\r\n    1\r\n}".into(),
        }),
        calls: RefCell::new(vec![]),
        parse_checks: Cell::new(0),
    };
    let request = EditSymbolRequest {
        symbol: "src/a.rs::a".into(), old_source: "fn a() {\n    1\n}".into(),
        new_source: "fn a() {\n    2\n}".into(), base_hash: None, dry_run: false,
    };
    let walls = match case {
        Case::OutsideWalls => Some("docs"),
        #[cfg(unix)]
        Case::LinkOutOfRoot => Some("docs"),
        _ => None,
    };
    #[cfg(unix)]
    let locked = match case {
        Case::OutsideWalls => Some(target.clone()),
        Case::LinkOutOfRoot => Some(outside.0.join("a.rs")),
        _ => None,
    };
    #[cfg(unix)]
    if let Some(path) = &locked { lock(path); }
    let result = if matches!(case, Case::RoundTrip) {
        plan_edit_symbol(&dir.0, &request, &ting)
    } else {
        plan_edit_symbol_within(&dir.0, walls, &request, &ting)
    };
    #[cfg(unix)]
    if let Some(path) = &locked { unlock(path); }
    match case {
        Case::RoundTrip => {
            let plan = result.unwrap();
            assert_eq!(plan.entry.path, "src/a.rs");
            assert_eq!(apply_within(&dir.0, None, &target, &plan, &ting).unwrap(), Applied { note: None, ting_told: true });
            assert_eq!(fs::read(&target).unwrap(), b"fn a() {\r\n    2\r\n}\r\n");
            assert_eq!(*ting.calls.borrow(), vec![vec!["src/a.rs".to_owned()]]);
        }
        Case::Stale => {
            match result {
                Err(EditSymbolRefusal::Answer { outcome, reason, candidates }) => {
                    assert_eq!(outcome, Outcome::Stale);
                    assert_eq!(reason, format!("Code Chi Ting read src/a.rs at hash {ting_hash}, but its hash on disk is {disk_hash}."));
                    assert!(candidates.is_empty());
                }
                other => panic!("expected stale answer, got {other:?}"),
            }
            assert_eq!(fs::read(&target).unwrap(), DISK);
            assert!(ting.calls.borrow().is_empty());
            assert_eq!(ting.parse_checks.get(), 0);
        }
        Case::Directory => match result {
            Err(EditSymbolRefusal::Disk(files::FilesError::Disk { path, .. })) => {
                assert_eq!(path, PathBuf::from("src/a.rs"));
            }
            other => panic!("expected disk error, got {other:?}"),
        },
        #[cfg(unix)]
        Case::LinkOutOfRoot => {
            match result {
                Err(EditSymbolRefusal::Answer { outcome, reason, candidates }) => {
                    assert_eq!(outcome, Outcome::Refused);
                    assert_eq!(reason, "src/a.rs: outside the repository root: src/a.rs");
                    assert!(candidates.is_empty());
                }
                other => panic!("expected outside-root refusal, got {other:?}"),
            }
            assert_eq!(fs::read(&target).unwrap(), DISK);
            assert_eq!(ting.parse_checks.get(), 0);
            assert!(ting.calls.borrow().is_empty());
        }
        Case::OutsideWalls => {
            match result {
                Err(EditSymbolRefusal::Answer { outcome, reason, candidates }) => {
                    assert_eq!(outcome, Outcome::Refused);
                    assert_eq!(reason, "src/a.rs: outside the zone walls: src/a.rs");
                    assert!(candidates.is_empty());
                }
                other => panic!("expected outside-walls refusal, got {other:?}"),
            }
            assert_eq!(fs::read(&target).unwrap(), DISK);
            assert_eq!(ting.parse_checks.get(), 0);
            assert!(ting.calls.borrow().is_empty());
        }
    }
}

macro_rules! edit_symbol_cases {
    ($($(#[$attr:meta])* $name:ident: $case:ident),+ $(,)?) => {
        $($(#[$attr])* #[test] fn $name() { check_edit_symbol(Case::$case); })+
    };
}

edit_symbol_cases! {
    edit_symbol_crlf_round_trip: RoundTrip,
    edit_symbol_ting_hash_behind_disk: Stale,
    edit_symbol_unreadable_file: Directory,
    edit_symbol_outside_walls: OutsideWalls,
    #[cfg(unix)]
    edit_symbol_link_out_of_root: LinkOutOfRoot,
}

fn check_resolve_edit_symbol(directory: bool) {
    let dir = ScratchDir::new();
    fs::create_dir(dir.0.join("src")).unwrap();
    if directory {
        fs::create_dir(dir.0.join("src/a.rs")).unwrap();
    }
    let ting = FakeTing {
        answer: SymbolAnswer::Found(FoundSymbol {
            place: SymbolPlace {
                id: "src/a.rs::a".into(), name: "a".into(), kind: "function".into(),
                file: "src/a.rs".into(), start_line: 1, end_line: 3,
                start_byte: 0, end_byte: 18, hash: files::hash_bytes(DISK),
            },
            source: "fn a() {\r\n    1\r\n}".into(),
        }),
        calls: RefCell::new(vec![]),
        parse_checks: Cell::new(0),
    };
    let request = EditSymbolRequest {
        symbol: "src/a.rs::a".into(), old_source: "fn a() {\n    1\n}".into(),
        new_source: "fn a() {\n    2\n}".into(), base_hash: None, dry_run: false,
    };
    let resolved = edits::resolve_edit_symbol(&dir.0, &request, &ting).unwrap();
    assert_eq!(resolved.path(), "src/a.rs");
    assert_eq!(ting.parse_checks.get(), 0);
    assert!(ting.calls.borrow().is_empty());
}

macro_rules! resolve_edit_symbol_cases {
    ($($name:ident: $directory:expr),+ $(,)?) => {
        $(#[test] fn $name() { check_resolve_edit_symbol($directory); })+
    };
}

resolve_edit_symbol_cases! {
    resolve_edit_symbol_directory: true,
    resolve_edit_symbol_absent: false,
}
