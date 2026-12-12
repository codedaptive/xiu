use crate::{LiveTing, TingClient};
use std::path::Path;
use ting::{ChangedAnswer, ParseCheckAnswer, Part, SymbolAnswer, TingError};

impl TingClient for LiveTing {
    fn answers(&self, part: Part) -> bool {
        ting::answers(part)
    }

    fn symbol(&self, repo: &Path, id_or_name: &str) -> Result<SymbolAnswer, TingError> {
        ting::symbol(repo, id_or_name)
    }

    fn parse_check(&self, repo: &Path, path: &str, content: &[u8]) -> Result<ParseCheckAnswer, TingError> {
        ting::parse_check(repo, path, content)
    }

    fn changed(&self, repo: &Path, paths: &[&str]) -> Result<ChangedAnswer, TingError> {
        ting::changed(repo, paths)
    }
}
