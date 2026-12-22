use crate::TingClient;
use std::path::Path;
use ting::{ChangedAnswer, ParseCheckAnswer, Part, SymbolAnswer, TingError};

impl<T: ting::Ting + ?Sized> TingClient for T {
    fn answers(&self, part: Part) -> bool {
        ting::Ting::answers(self, part)
    }

    fn symbol(&self, repo: &Path, id_or_name: &str) -> Result<SymbolAnswer, TingError> {
        ting::Ting::symbol(self, repo, id_or_name)
    }

    fn parse_check(&self, repo: &Path, path: &str, content: &[u8]) -> Result<ParseCheckAnswer, TingError> {
        ting::Ting::parse_check(self, repo, path, content)
    }

    fn changed(&self, repo: &Path, paths: &[&str]) -> Result<ChangedAnswer, TingError> {
        ting::Ting::changed(self, repo, paths)
    }
}
