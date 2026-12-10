use crate::fake_ting::FakeTing;
use crate::TingClient;
use std::path::Path;
use ting::{ChangedAnswer, ParseCheckAnswer, Part, SymbolAnswer, TingError};

impl TingClient for FakeTing {
    fn answers(&self, part: Part) -> bool {
        self.answers_a && part == Part::A
    }

    fn symbol(&self, _repo: &Path, _id_or_name: &str) -> Result<SymbolAnswer, TingError> {
        self.symbol.clone()
    }

    fn parse_check(&self, _repo: &Path, _path: &str, _content: &[u8]) -> Result<ParseCheckAnswer, TingError> {
        self.check.clone()
    }

    fn changed(&self, _repo: &Path, paths: &[&str]) -> Result<ChangedAnswer, TingError> {
        self.calls.borrow_mut().push(paths.iter().map(|path| (*path).to_string()).collect());
        self.changed.clone()
    }
}
