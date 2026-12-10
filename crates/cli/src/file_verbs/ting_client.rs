use std::path::Path;
use ting::{ParseCheckAnswer, Part, TingError};

/// What the file and symbol verbs ask of Code Chi Ting: whether it answers a part of its contract, and A3's parse
/// check of a file's new content. `LiveTing` asks the installed `ccting`; unit tests give a fake.
pub trait TingClient {
    /// Whether Ting answers every command of `part`.
    fn answers(&self, part: Part) -> bool;
    /// Whether `content`, as the new text of `path` (relative to `repo`), parses.
    fn parse_check(&self, repo: &Path, path: &str, content: &[u8]) -> Result<ParseCheckAnswer, TingError>;
}
