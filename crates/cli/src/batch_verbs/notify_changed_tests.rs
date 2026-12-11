use super::notify_changed;
use edits::TingClient;
use std::cell::RefCell;
use std::path::Path;
use ting::{ChangedAnswer, ParseCheckAnswer, Part, RefusedPath, SymbolAnswer, TingError};

/// A Ting that answers part A or not, gives one `changed` answer, and records each `changed` call's paths.
struct FakeTing {
    answers_a: bool,
    changed: Result<ChangedAnswer, TingError>,
    calls: RefCell<Vec<Vec<String>>>,
}

impl TingClient for FakeTing {
    fn answers(&self, part: Part) -> bool {
        part == Part::A && self.answers_a
    }

    fn parse_check(&self, _repo: &Path, _path: &str, _content: &[u8]) -> Result<ParseCheckAnswer, TingError> {
        Err(TingError::NotAvailable)
    }

    fn changed(&self, _repo: &Path, paths: &[&str]) -> Result<ChangedAnswer, TingError> {
        self.calls.borrow_mut().push(paths.iter().map(|path| path.to_string()).collect());
        self.changed.clone()
    }

    fn symbol(&self, _repo: &Path, _id_or_name: &str) -> Result<SymbolAnswer, TingError> {
        Err(TingError::NotAvailable)
    }
}

fn accepted() -> Result<ChangedAnswer, TingError> {
    Ok(ChangedAnswer { accepted: vec!["a.txt".to_string(), "moved/b.txt".to_string()], refused: Vec::new() })
}

#[test]
fn notify_changed_tells_ting_once_for_every_path_or_says_why_not() {
    let both = vec!["a.txt".to_string(), "moved/b.txt".to_string()];
    let refused = Ok(ChangedAnswer {
        accepted: vec!["a.txt".to_string()],
        refused: vec![RefusedPath { path: "moved/b.txt".to_string(), reason: "outside the index".to_string() }],
    });
    let rows = [
        ("told", true, accepted(), both.clone(), None, vec![both.clone()]),
        ("nothing to tell", true, accepted(), Vec::new(), None, Vec::new()),
        ("no part A", false, accepted(), both.clone(),
         Some("Code Chi Ting was not told of the change: Code Chi Ting does not answer part A"), Vec::new()),
        ("not available", true, Err(TingError::NotAvailable), both.clone(),
         Some("Code Chi Ting was not told of the change: Code Chi Ting is not available"), vec![both.clone()]),
        ("refused one", true, refused, both.clone(),
         Some("Code Chi Ting was not told of the change: Ting refused moved/b.txt: outside the index"),
         vec![both.clone()]),
    ];
    for (name, answers_a, changed, paths, want, calls) in rows {
        let ting = FakeTing { answers_a, changed, calls: RefCell::new(Vec::new()) };
        assert_eq!(notify_changed(&ting, Path::new("/repo"), &paths).as_deref(), want, "{name}");
        assert_eq!(*ting.calls.borrow(), calls, "{name}");
    }
}
