// codechi:test zut
use super::write_symbol_batch;
use crate::answer::{Outcome, RefusalKind};
use crate::args::Verb;
use crate::batch_verbs::WriteScope;
use edits::LinesChanged;
use files::{Disk, Eol, MemoryDisk};
use std::path::Path;
use ting::{FakeTing, ParseCheckAnswer, TingError};

#[test]
fn write_symbol_batch_results() {
    for (name, dry_run, unsupported, notify_fails, outcome, checked, told) in [
        ("plan", true, false, false, Outcome::Planned, true, true),
        ("write", false, false, false, Outcome::Written, true, true),
        ("unchecked", true, true, false, Outcome::Planned, false, true),
        ("notification failed", false, false, true, Outcome::Written, true, false),
    ] {
        let disk = MemoryDisk::new();
        let repo = Path::new("/repo");
        disk.create_dir_all(repo).unwrap();
        let mut ting = FakeTing::default();
        if unsupported {
            ting.parse_checks.insert(b"new\n".to_vec(), Ok(ParseCheckAnswer::Unsupported { reason: "no parser".into() }));
        }
        if notify_fails {
            ting.change = Some(Err(TingError::NotAvailable));
        }
        let scope = WriteScope { disk: &disk, repo, walls: None, stop: None };
        let writes = vec![("a.rs".into(), None, 0, b"new\n".to_vec(), LinesChanged(Some((1, 1))), Eol::Lf)];
        let answer = write_symbol_batch(Verb::Rename, b"request", writes, dry_run, scope, &ting).unwrap();
        assert_eq!(answer.outcome, outcome, "{name}");
        assert_eq!(answer.parse_checked, checked, "{name}");
        assert_eq!(answer.ting_told, told, "{name}");
        assert_eq!(answer.files[0].path, "a.rs", "{name}");
        if unsupported {
            assert_eq!(answer.reason.as_deref(), Some("the parse check was not run: no parser"), "{name}");
        }
        if notify_fails {
            assert_eq!(answer.next, "run ccting changed a.rs once Code Chi Ting answers, or let its watcher catch up", "{name}");
        }
        if dry_run {
            assert!(disk.read(&repo.join("a.rs")).is_err(), "{name}");
            assert!(ting.changed.borrow().is_empty(), "{name}");
        } else {
            assert_eq!(disk.read(&repo.join("a.rs")).unwrap(), b"new\n", "{name}");
            assert_eq!(*ting.changed.borrow(), vec![vec!["a.rs"]], "{name}");
        }
    }
}

#[test]
fn write_symbol_batch_parse_refusals() {
    for (name, bytes, result, reason, kind) in [
        ("first write", b"first".as_slice(), Ok(ParseCheckAnswer::Errors(vec![])), "a.rs would not parse", RefusalKind::ParseError),
        ("second write", b"second".as_slice(), Ok(ParseCheckAnswer::Errors(vec![])), "b.rs would not parse", RefusalKind::ParseError),
        ("outside repo", b"second".as_slice(), Err(TingError::OutsideRepo { index: "/other".into() }), "/other", RefusalKind::OtherFolderIndex),
    ] {
        let disk = MemoryDisk::new();
        let repo = Path::new("/repo");
        disk.create_dir_all(repo).unwrap();
        let mut ting = FakeTing::default();
        ting.parse_checks.insert(bytes.to_vec(), result);
        let scope = WriteScope { disk: &disk, repo, walls: None, stop: None };
        let writes = vec![
            ("a.rs".into(), None, 0, b"first".to_vec(), LinesChanged(Some((1, 1))), Eol::Lf),
            ("b.rs".into(), None, 0, b"second".to_vec(), LinesChanged(Some((1, 1))), Eol::Lf),
        ];
        let answer = write_symbol_batch(Verb::Rename, b"request", writes, false, scope, &ting).unwrap_err();
        assert_eq!(answer.outcome, Outcome::Refused, "{name}");
        assert_eq!(answer.kind, Some(kind), "{name}");
        assert!(answer.reason.as_deref().unwrap().contains(reason), "{name}");
        assert!(disk.read(&repo.join("a.rs")).is_err(), "{name}");
        assert!(disk.read(&repo.join("b.rs")).is_err(), "{name}");
    }
}

#[test]
fn write_symbol_batch_repeated() {
    let disk = MemoryDisk::new();
    let repo = Path::new("/repo");
    disk.create_dir_all(repo).unwrap();
    let ting = FakeTing::default();
    let scope = WriteScope { disk: &disk, repo, walls: None, stop: None };
    let writes = vec![("a.rs".into(), None, 0, b"new\n".to_vec(), LinesChanged(Some((1, 1))), Eol::Lf)];
    let first = write_symbol_batch(Verb::Rename, b"request", writes.clone(), false, scope, &ting).unwrap();
    let repeated = write_symbol_batch(Verb::Rename, b"request", writes, false, scope, &ting).unwrap();
    assert_eq!(first.outcome, Outcome::Written);
    assert_eq!(repeated.outcome, Outcome::Written);
    assert!(repeated.repeated);
    assert_eq!(repeated.reason.as_deref(), Some("already written; nothing changed"));
    assert_eq!(repeated.files.len(), 1);
    assert_eq!(repeated.files[0].path, "a.rs");
    assert_eq!(repeated.files[0].old_chars, 0);
    assert_eq!(repeated.files[0].lines_changed, LinesChanged(None));
    assert_eq!(repeated.files[0].eol, None);
    assert_eq!(disk.read(&repo.join("a.rs")).unwrap(), b"new\n");
    assert_eq!(ting.changed.borrow().len(), 1);
}
