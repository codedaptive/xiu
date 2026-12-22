// codechi:test zut
use crate::{plan_resolved_edit_symbol_on, resolve_edit_symbol, EditSymbolRefusal, EditSymbolRequest, Outcome, TingClient};
use crate::RefusalCause::{IndexBehind, PathRefused};
use files::{Disk, MemoryDisk};
use std::cell::Cell;
use std::path::Path;
use ting::{ChangedAnswer, FakeTing, FoundSymbol, ParseCheckAnswer, Part, SymbolAnswer, SymbolPlace, TingError};

struct CountingTing<'a> {
    inner: &'a FakeTing,
    parse_checks: Cell<usize>,
}

impl TingClient for CountingTing<'_> {
    fn answers(&self, part: Part) -> bool {
        TingClient::answers(self.inner, part)
    }

    fn symbol(&self, repo: &Path, id_or_name: &str) -> Result<SymbolAnswer, TingError> {
        TingClient::symbol(self.inner, repo, id_or_name)
    }

    fn parse_check(&self, repo: &Path, path: &str, content: &[u8]) -> Result<ParseCheckAnswer, TingError> {
        self.parse_checks.set(self.parse_checks.get() + 1);
        TingClient::parse_check(self.inner, repo, path, content)
    }

    fn changed(&self, repo: &Path, paths: &[&str]) -> Result<ChangedAnswer, TingError> {
        TingClient::changed(self.inner, repo, paths)
    }
}

#[test]
fn plans_resolved_symbol_on_disk() {
    let original = b"fn a() {\r\n    1\r\n}\r\n";
    let disk_hash = files::hash_bytes(original);
    let old_hash = files::hash_bytes(b"old");
    let stale_reason = format!(
        "Code Chi Ting read src/a.rs at hash {old_hash}, but its hash on disk is {disk_hash}."
    );
    for (name, walls, expected) in [
        ("stale", None, Some((IndexBehind, Outcome::Stale, stale_reason.as_str()))),
        ("outside walls", Some("docs"), Some((PathRefused, Outcome::Refused, "src/a.rs: outside the zone walls: src/a.rs"))),
        ("outside root", Some("docs"), Some((PathRefused, Outcome::Refused, "src/a.rs: outside the repository root: src/a.rs"))),
        ("folder", None, Some((PathRefused, Outcome::Refused, "src/a.rs: is a folder"))),
        ("dangling symlink", None, Some((PathRefused, Outcome::Refused, "src/a.rs: is a dangling symlink"))),
        ("found", None, None),
    ] {
        let disk = MemoryDisk::new();
        let repo = Path::new("/repo");
        disk.create_dir(repo).unwrap();
        if name == "outside root" {
            disk.create_dir(Path::new("/outside")).unwrap();
            disk.write_new(Path::new("/outside/a.rs"), original).unwrap();
            disk.symlink(Path::new("/outside"), &repo.join("src")).unwrap();
        } else {
            disk.create_dir(&repo.join("src")).unwrap();
            match name {
                "folder" => disk.create_dir(&repo.join("src/a.rs")).unwrap(),
                "dangling symlink" => disk.symlink(Path::new("gone"), &repo.join("src/a.rs")).unwrap(),
                _ => disk.write_new(&repo.join("src/a.rs"), original).unwrap(),
            }
        }
        let hash = if name == "stale" { &old_hash } else { &disk_hash };
        let found = FoundSymbol {
            place: SymbolPlace {
                id: "src/a.rs::a".into(), name: "a".into(), kind: "function".into(),
                file: "src/a.rs".into(), start_line: 1, end_line: 3,
                start_byte: 0, end_byte: 18, hash: hash.clone(),
            },
            source: "fn a() {\r\n    1\r\n}".into(),
        };
        let ting = FakeTing {
            symbols: [("src/a.rs::a".into(), Ok(SymbolAnswer::Found(found)))].into(),
            parse: Some(Ok(ParseCheckAnswer::Parses)),
            ..Default::default()
        };
        let request = EditSymbolRequest {
            symbol: "src/a.rs::a".into(), old_source: "fn a() {\n    1\n}".into(),
            new_source: "fn a() {\n    2\n}".into(), base_hash: None, dry_run: false,
        };
        let resolved = resolve_edit_symbol(repo, &request, &ting).unwrap();
        let target = repo.join("src/a.rs");
        let before = (disk.symlink_metadata(&target).ok(), disk.read(&target).ok());
        let counting = CountingTing { inner: &ting, parse_checks: Cell::new(0) };
        let actual = plan_resolved_edit_symbol_on(&disk, repo, walls, &request, &resolved, &counting);
        assert_eq!((disk.symlink_metadata(&target).ok(), disk.read(&target).ok()), before, "{name}");
        match (actual, expected) {
            (Err(EditSymbolRefusal::Answer { cause, outcome, reason, candidates }), Some((want_cause, want_outcome, want_reason))) => {
                assert_eq!(cause, want_cause, "{name}");
                assert_eq!(outcome, want_outcome, "{name}");
                assert_eq!(reason, want_reason, "{name}");
                assert!(candidates.is_empty(), "{name}");
                assert!(ting.changed.borrow().is_empty(), "{name}");
                assert_eq!(counting.parse_checks.get(), 0, "{name}");
            }
            (Ok(plan), None) => {
                assert_eq!(plan.entry.path, "src/a.rs", "{name}");
                assert_eq!(plan.bytes, b"fn a() {\r\n    2\r\n}\r\n", "{name}");
                assert_eq!(counting.parse_checks.get(), 1, "{name}");
            }
            (actual, _) => panic!("{name}: unexpected result {actual:?}"),
        }
    }
}
