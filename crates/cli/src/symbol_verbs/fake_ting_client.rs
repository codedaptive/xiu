use super::FakeTing;
use std::path::Path;
use ting::{ChangedAnswer, ParseCheckAnswer, Part, SymbolAnswer, TingError};

impl edits::TingClient for FakeTing {
    fn answers(&self, _: Part) -> bool {
        !self.unavailable
    }

    fn symbol(&self, _: &Path, id: &str) -> Result<SymbolAnswer, TingError> {
        self.symbols.get(id).cloned().unwrap_or(Err(TingError::NotAvailable))
    }

    fn parse_check(&self, _: &Path, _: &str, _: &[u8]) -> Result<ParseCheckAnswer, TingError> {
        self.parse.clone().unwrap_or(Ok(ParseCheckAnswer::Parses))
    }

    fn changed(&self, _: &Path, paths: &[&str]) -> Result<ChangedAnswer, TingError> {
        let accepted: Vec<_> = paths.iter().map(|s| s.to_string()).collect();
        self.changed.borrow_mut().push(accepted.clone());
        self.change.clone().unwrap_or(Ok(ChangedAnswer { accepted, refused: vec![] }))
    }
}
