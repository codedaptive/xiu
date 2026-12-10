use crate::TingClient;
use std::path::Path;
use ting::{ChangedAnswer, ParseCheckAnswer, Part, TingError};

/// The installed Code Chi Ting, reached through the ting crate (it runs `ccting`).
pub struct LiveTing;

impl TingClient for LiveTing {
    fn answers(&self, part: Part) -> bool {
        ting::answers(part)
    }

    fn parse_check(&self, repo: &Path, path: &str, content: &[u8]) -> Result<ParseCheckAnswer, TingError> {
        ting::parse_check(repo, path, content)
    }

    fn changed(&self, repo: &Path, paths: &[&str]) -> Result<ChangedAnswer, TingError> {
        ting::changed(repo, paths)
    }
}
