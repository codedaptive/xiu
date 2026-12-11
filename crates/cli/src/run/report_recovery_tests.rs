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

/// What the answer and Ting hold afterwards: the recovered batches, the reason, the next step, the paths told.
type Want = (Vec<(String, bool)>, Option<&'static str>, &'static str, Vec<Vec<&'static str>>);

/// One row: its name, the records, dry_run, whether Ting answers, the command's outcome and reason, and the want.
type Row = (&'static str, Vec<files::Recovered>, bool, bool, Outcome, Option<&'static str>, Want);

#[test]
fn report_recovery_lists_the_batches_and_tells_ting_of_restored_files() {
    let ones = "1".repeat(64);
    let twos = "2".repeat(64);
    let restored = || vec![record('1', &["one.txt", "sub/two.txt"]), record('2', &["one.txt"])];
    let rows: Vec<Row> = vec![
        ("no records", Vec::new(), false, true, Outcome::Written, None, (Vec::new(), None, "the command's next", Vec::new())),
        (
            "dry run",
            vec![record('1', &["one.txt"])],
            true,
            false,
            Outcome::Planned,
            None,
            (vec![(ones.clone(), true)], None, "the command's next", Vec::new()),
        ),
        (
            "Ting takes the restored files",
            restored(),
            false,
            true,
            Outcome::Written,
            None,
            (
                vec![(ones.clone(), false), (twos.clone(), false)],
                None,
                "the command's next",
                vec![vec!["one.txt", "sub/two.txt"]],
            ),
        ),
        (
            "no Ting, written",
            restored(),
            false,
            false,
            Outcome::Written,
            Some("edit note"),
            (
                vec![(ones.clone(), false), (twos.clone(), false)],
                Some("edit note; Code Chi Ting was not told of the change: Code Chi Ting does not answer part A"),
                "run ccting changed one.txt sub/two.txt target.txt once Code Chi Ting answers, or let its watcher catch up",
                Vec::new(),
            ),
        ),
        (
            "no Ting, refused",
            restored(),
            false,
            false,
            Outcome::Refused,
            None,
            (
                vec![(ones.clone(), false), (twos.clone(), false)],
                Some("Code Chi Ting was not told of the change: Code Chi Ting does not answer part A"),
                "the command's next; run ccting changed one.txt sub/two.txt once Code Chi Ting answers, or let its \
                 watcher catch up",
                Vec::new(),
            ),
        ),
    ];
    for (row, records, dry_run, answers, outcome, reason, want) in rows {
        let ting = FakeTing { answers, told: RefCell::new(Vec::new()) };
        let files = vec![file("target.txt"), file("one.txt")];
        let mut answer = file_answer(Verb::EditFile, outcome, files, reason.map(str::to_string));
        answer.next = "the command's next".to_string();
        report_recovery(&mut answer, &records, dry_run, Path::new("/repo"), &ting);
        let recovered: Vec<(String, bool)> =
            answer.recovered.iter().map(|entry| (entry.batch_id.clone(), entry.planned)).collect();
        let (want_recovered, want_reason, want_next, want_told) = want;
        assert_eq!(recovered, want_recovered, "{row}: recovered");
        assert_eq!(answer.reason.as_deref(), want_reason, "{row}: reason");
        assert_eq!(answer.next, want_next, "{row}: next");
        assert_eq!(ting.told.into_inner(), want_told, "{row}: told");
    }
}
