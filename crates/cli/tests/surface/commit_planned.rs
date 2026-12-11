use cli::{commit_planned, Outcome, Verb};
use edits::{FileEntry, LinesChanged, PlannedWrite, TingClient};
use files::Eol;
use std::fs;
use std::path::Path;
use ting::{ChangedAnswer, ParseCheckAnswer, Part, SymbolAnswer, TingError};

/// A Ting that answers part A and gives `changed` its one answer.
struct FakeTing {
    changed: Result<ChangedAnswer, TingError>,
}

impl TingClient for FakeTing {
    fn answers(&self, part: Part) -> bool {
        part == Part::A
    }

    fn parse_check(&self, _repo: &Path, _path: &str, _content: &[u8]) -> Result<ParseCheckAnswer, TingError> {
        Err(TingError::NotAvailable)
    }

    fn changed(&self, _repo: &Path, _paths: &[&str]) -> Result<ChangedAnswer, TingError> {
        self.changed.clone()
    }

    fn symbol(&self, _repo: &Path, _id_or_name: &str) -> Result<SymbolAnswer, TingError> {
        Err(TingError::NotAvailable)
    }
}

struct Row {
    name: &'static str,
    dry_run: bool,
    create: bool,
    on_disk: Option<&'static [u8]>,
    /// A file sits where the target's parent folder would be.
    parent_file: bool,
    target: &'static str,
    walls: Option<&'static str>,
    changed: Result<ChangedAnswer, TingError>,
    want_outcome: Outcome,
    want_files: Vec<&'static str>,
    /// `{target}` stands for the target's full path.
    want_reason: &'static str,
    want_next: &'static str,
    want_disk: Option<&'static [u8]>,
}

const TOLD: Result<ChangedAnswer, TingError> = Ok(ChangedAnswer { accepted: Vec::new(), refused: Vec::new() });

#[test]
fn commit_planned_answers_dry_runs_writes_and_failed_writes() {
    let rows = [
        Row {
            name: "dry run",
            dry_run: true,
            create: false,
            on_disk: None,
            parent_file: false,
            target: "a.txt",
            walls: None,
            changed: TOLD,
            want_outcome: Outcome::Planned,
            want_files: vec!["a.txt"],
            want_reason: "the parse check was not run",
            want_next: "run it again without --dry-run to write it",
            want_disk: None,
        },
        Row {
            name: "written, Ting told",
            dry_run: false,
            create: false,
            on_disk: Some(b"old\n"),
            parent_file: false,
            target: "a.txt",
            walls: None,
            changed: TOLD,
            want_outcome: Outcome::Written,
            want_files: vec!["a.txt"],
            want_reason: "the parse check was not run",
            want_next: "pass new_hash as base_hash on your next change to this file",
            want_disk: Some(b"new\n"),
        },
        Row {
            name: "written, Ting not told",
            dry_run: false,
            create: false,
            on_disk: None,
            parent_file: false,
            target: "a.txt",
            walls: None,
            changed: Err(TingError::NotAvailable),
            want_outcome: Outcome::Written,
            want_files: vec!["a.txt"],
            want_reason:
                "the parse check was not run; Code Chi Ting was not told of the change: Code Chi Ting is not available",
            want_next: "run ccting changed a.txt once Code Chi Ting answers, or let its watcher catch up",
            want_disk: Some(b"new\n"),
        },
        Row {
            name: "create over a file already there",
            dry_run: false,
            create: true,
            on_disk: Some(b"old\n"),
            parent_file: false,
            target: "a.txt",
            walls: None,
            changed: TOLD,
            want_outcome: Outcome::Refused,
            want_files: vec![],
            want_reason: "a.txt already exists",
            want_next: "fix what the reason names and run it again; nothing was written",
            want_disk: Some(b"old\n"),
        },
        Row {
            name: "target outside the walls",
            dry_run: false,
            create: false,
            on_disk: Some(b"old\n"),
            parent_file: false,
            target: "a.txt",
            walls: Some("inside"),
            changed: TOLD,
            want_outcome: Outcome::Refused,
            want_files: vec![],
            want_reason: "a.txt: outside the zone walls: a.txt",
            want_next: "fix what the reason names and run it again; nothing was written",
            want_disk: Some(b"old\n"),
        },
        Row {
            name: "target outside the repository",
            dry_run: false,
            create: false,
            on_disk: None,
            parent_file: false,
            target: "../outside.txt",
            walls: None,
            changed: TOLD,
            want_outcome: Outcome::Refused,
            want_files: vec![],
            want_reason: "{target}: outside the repository root: {target}",
            want_next: "fix what the reason names and run it again; nothing was written",
            want_disk: None,
        },
        Row {
            name: "target in a missing folder",
            dry_run: false,
            create: false,
            on_disk: None,
            parent_file: false,
            target: "missing/a.txt",
            walls: None,
            changed: TOLD,
            want_outcome: Outcome::Written,
            want_files: vec!["missing/a.txt"],
            want_reason: "the parse check was not run",
            want_next: "pass new_hash as base_hash on your next change to this file",
            want_disk: Some(b"new\n"),
        },
        Row {
            name: "target under a file",
            dry_run: false,
            create: false,
            on_disk: None,
            parent_file: true,
            target: "a.txt/b.txt",
            walls: None,
            changed: TOLD,
            want_outcome: Outcome::Refused,
            want_files: vec![],
            want_reason: "a.txt/b.txt: is under a file, not a folder",
            want_next: "fix what the reason names and run it again; nothing was written",
            want_disk: None,
        },
    ];
    let root = std::env::temp_dir().join(format!("ccxiu-commit-planned-{}", std::process::id()));
    for (index, row) in rows.into_iter().enumerate() {
        let repo = root.join(index.to_string());
        fs::create_dir_all(&repo).unwrap();
        let target = match row.target.strip_prefix("../") {
            Some(sibling) => root.join(sibling),
            None => repo.join(row.target),
        };
        if let Some(bytes) = row.on_disk {
            fs::write(&target, bytes).unwrap();
        }
        if row.parent_file {
            fs::write(target.parent().unwrap(), b"old\n").unwrap();
        }
        let plan = PlannedWrite {
            entry: FileEntry {
                path: row.target.to_string(),
                old_hash: None,
                new_hash: Some("h1".to_string()),
                lines_changed: LinesChanged(Some((1, 1))),
                eol: Eol::Lf,
            },
            bytes: b"new\n".to_vec(),
            old_chars: 4,
            create: row.create,
            note: Some("the parse check was not run".to_string()),
        };
        let ting = FakeTing { changed: row.changed };
        let answer = commit_planned(Verb::Write, plan, row.dry_run, &repo, row.walls, &target, &ting);
        let files: Vec<&str> = answer.files.iter().map(|file| file.path.as_str()).collect();
        let disk = fs::read(&target).ok();
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(answer.outcome, row.want_outcome, "{}", row.name);
        assert_eq!(files, row.want_files, "{}", row.name);
        let want_reason = row.want_reason.replace("{target}", &target.display().to_string());
        assert_eq!(answer.reason.unwrap_or_default(), want_reason, "{}", row.name);
        assert_eq!(answer.next, row.want_next, "{}", row.name);
        assert_eq!(disk.as_deref(), row.want_disk, "{}", row.name);
    }
}
