use crate::TingClient;
use std::cell::RefCell;
use std::path::Path;
use ting::{ChangedAnswer, ParseCheckAnswer, Part, TingError};

/// The unit tests' Ting: whether it answers part A, the parse-check answer it gives, the `changed` answer it
/// gives, and the paths of each `changed` call, in order.
pub(crate) struct FakeTing {
    pub(crate) answers_a: bool,
    pub(crate) check: Result<ParseCheckAnswer, TingError>,
    pub(crate) changed: Result<ChangedAnswer, TingError>,
    pub(crate) calls: RefCell<Vec<Vec<String>>>,
}

impl FakeTing {
    /// A Ting that answers part A, finds every content parses, and answers `changed` refusing nothing and accepting
    /// nothing.
    pub(crate) fn parses() -> Self {
        Self::checking(true, Ok(ParseCheckAnswer::Parses))
    }

    /// A Ting that answers part A or not, gives `check` to every parse check, and answers `changed`
    /// refusing nothing and accepting nothing.
    pub(crate) fn checking(answers_a: bool, check: Result<ParseCheckAnswer, TingError>) -> Self {
        Self {
            answers_a,
            check,
            changed: Ok(ChangedAnswer { accepted: Vec::new(), refused: Vec::new() }),
            calls: RefCell::new(Vec::new()),
        }
    }
}

impl TingClient for FakeTing {
    fn answers(&self, part: Part) -> bool {
        self.answers_a && part == Part::A
    }

    fn parse_check(&self, _repo: &Path, _path: &str, _content: &[u8]) -> Result<ParseCheckAnswer, TingError> {
        self.check.clone()
    }

    fn changed(&self, _repo: &Path, paths: &[&str]) -> Result<ChangedAnswer, TingError> {
        self.calls.borrow_mut().push(paths.iter().map(|path| (*path).to_string()).collect());
        self.changed.clone()
    }
}
