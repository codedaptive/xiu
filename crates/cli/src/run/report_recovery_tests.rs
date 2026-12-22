// codechi:test zut
use super::report_recovery;
use crate::answer::{file_answer, FileChange, Outcome};
use crate::args::Verb;
use edits::{LinesChanged, TingClient};
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use ting::{ChangedAnswer, ParseCheckAnswer, Part, SymbolAnswer, TingError};

/// A Ting that answers every part, or none, and keeps the paths of each `changed` call.
struct FakeTing {
    answers: bool,
    told: RefCell<Vec<Vec<String>>>,
}

impl TingClient for FakeTing {
    fn answers(&self, _part: Part) -> bool {
        self.answers
    }

    fn parse_check(&self, _repo: &Path, _path: &str, _content: &[u8]) -> Result<ParseCheckAnswer, TingError> {
        Err(TingError::NotAvailable)
    }

    fn changed(&self, _repo: &Path, paths: &[&str]) -> Result<ChangedAnswer, TingError> {
        let paths: Vec<String> = paths.iter().map(|path| path.to_string()).collect();
        self.told.borrow_mut().push(paths.clone());
        Ok(ChangedAnswer { accepted: paths, refused: Vec::new() })
    }

    fn symbol(&self, _repo: &Path, _id_or_name: &str) -> Result<SymbolAnswer, TingError> {
        Err(TingError::NotAvailable)
    }
}

fn record(id: char, files: &[&str]) -> files::Recovered {
    files::Recovered {
        batch_id: id.to_string().repeat(64),
        action: files::RecoveryAction::Undone,
        files: files.iter().map(|path| path.split('/').collect::<PathBuf>()).collect(),
    }
}

fn file(path: &str) -> FileChange {
    FileChange {
        path: path.to_string(),
        old_hash: None,
        old_chars: 0,
        new_hash: None,
        lines_changed: LinesChanged::default(),
        eol: None,
    }
}

fn kept(id: char, paths: &[&str]) -> files::Kept {
    files::Kept::new(
        id.to_string().repeat(64),
        paths.iter().map(|path| path.split('/').collect::<PathBuf>()).collect(),
    )
}

struct Row {
    name: &'static str,
    recovered: Vec<files::Recovered>,
    kept: Vec<files::Kept>,
    dry_run: bool,
    answers: bool,
    outcome: Outcome,
    reason: Option<&'static str>,
    next: &'static str,
    want_recovered: Vec<(String, bool)>,
    want_kept: Vec<(String, Vec<&'static str>)>,
    want_reason: Option<&'static str>,
    want_next: &'static str,
    ting_told: bool,
    want_told: Vec<Vec<&'static str>>,
}

#[test]
fn report_recovery_lists_the_batches_and_tells_ting_of_restored_files() {
    let ones = "1".repeat(64);
    let twos = "2".repeat(64);
    let threes = "3".repeat(64);
    let restored = || vec![record('1', &["one.txt", "sub/two.txt"]), record('2', &["one.txt"])];
    let outside = || vec![kept('3', &["outside/a.txt", "outside/in"])];
    let want_outside = || vec![(threes.clone(), vec!["outside/a.txt", "outside/in"])];
    let base = || Row {
        name: "no records",
        recovered: Vec::new(),
        kept: Vec::new(),
        dry_run: false,
        answers: true,
        outcome: Outcome::Written,
        reason: None,
        next: "the command's next",
        want_recovered: Vec::new(),
        want_kept: Vec::new(),
        want_reason: None,
        want_next: "the command's next",
        ting_told: true,
        want_told: Vec::new(),
    };
    let rows = vec![
        base(),
        Row {
            name: "dry run",
            recovered: vec![record('1', &["one.txt"])],
            dry_run: true,
            answers: false,
            outcome: Outcome::Planned,
            want_recovered: vec![(ones.clone(), true)],
            ..base()
        },
        Row {
            name: "Ting takes the restored files",
            recovered: restored(),
            want_recovered: vec![(ones.clone(), false), (twos.clone(), false)],
            want_told: vec![vec!["one.txt", "sub/two.txt"]],
            ..base()
        },
        Row {
            name: "no Ting, written",
            recovered: restored(),
            answers: false,
            reason: Some("edit note"),
            want_recovered: vec![(ones.clone(), false), (twos.clone(), false)],
            ting_told: false,
            want_reason: Some("edit note; Code Chi Ting was not told of the change: Code Chi Ting does not answer part A"),
            want_next: "run ccting changed one.txt sub/two.txt target.txt once Code Chi Ting answers, or let its watcher \
                        catch up",
            ..base()
        },
        Row {
            name: "no Ting, refused",
            recovered: restored(),
            answers: false,
            outcome: Outcome::Refused,
            want_recovered: vec![(ones.clone(), false), (twos.clone(), false)],
            ting_told: false,
            want_reason: Some("Code Chi Ting was not told of the change: Code Chi Ting does not answer part A"),
            want_next: "the command's next; run ccting changed one.txt sub/two.txt once Code Chi Ting answers, or let its \
                        watcher catch up",
            ..base()
        },
        Row {
            name: "kept, written",
            kept: outside(),
            want_kept: want_outside(),
            want_next: "the command's next; recover it from a session without walls",
            ..base()
        },
        Row {
            name: "kept, dry run",
            kept: outside(),
            dry_run: true,
            outcome: Outcome::Planned,
            want_kept: want_outside(),
            want_next: "the command's next; recover it from a session without walls",
            ..base()
        },
        Row {
            name: "kept, empty next",
            kept: outside(),
            outcome: Outcome::Refused,
            next: "",
            want_kept: want_outside(),
            want_next: "recover it from a session without walls",
            ..base()
        },
        Row {
            name: "kept, empty next, no Ting, refused",
            recovered: restored(),
            kept: outside(),
            answers: false,
            outcome: Outcome::Refused,
            next: "",
            want_recovered: vec![(ones.clone(), false), (twos.clone(), false)],
            want_kept: want_outside(),
            ting_told: false,
            want_reason: Some("Code Chi Ting was not told of the change: Code Chi Ting does not answer part A"),
            want_next: "run ccting changed one.txt sub/two.txt once Code Chi Ting answers, or let its watcher catch up; \
                        recover it from a session without walls",
            ..base()
        },
    ];
    for row in rows {
        let name = row.name;
        let ting = FakeTing { answers: row.answers, told: RefCell::new(Vec::new()) };
        let files = vec![file("target.txt"), file("one.txt")];
        let mut answer = file_answer(Verb::EditFile, row.outcome, files, row.reason.map(str::to_string));
        answer.next = row.next.to_string();
        let report = files::RecoveryReport::new(row.recovered, row.kept, None);
        report_recovery(&mut answer, &report, row.dry_run, Path::new("/repo"), &ting);
        let recovered: Vec<(String, bool)> =
            answer.recovered.iter().map(|entry| (entry.batch_id.clone(), entry.planned)).collect();
        let kept: Vec<(String, Vec<&str>)> = answer
            .kept
            .iter()
            .map(|entry| (entry.batch_id.clone(), entry.paths.iter().map(String::as_str).collect()))
            .collect();
        assert_eq!(recovered, row.want_recovered, "{name}: recovered");
        assert_eq!(kept, row.want_kept, "{name}: kept");
        assert_eq!(answer.reason.as_deref(), row.want_reason, "{name}: reason");
        assert_eq!(answer.ting_told, row.ting_told, "{name}: ting_told");
        assert_eq!(answer.next, row.want_next, "{name}: next");
        assert_eq!(ting.told.into_inner(), row.want_told, "{name}: told");
    }
}
