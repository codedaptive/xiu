use std::path::Path;
use ting::{ChangedAnswer, ParseCheckAnswer, Part, TingError};

/// What the one-file changes ask of Code Chi Ting: whether it answers a part of its contract, A3's parse check of
/// a file's new content, and A4's notice that files changed. `LiveTing` asks the installed `ccting`; unit tests
/// give a fake.
pub trait TingClient {
    /// Whether Ting answers every command of `part`.
    fn answers(&self, part: Part) -> bool;
    /// Whether `content`, as the new text of `path` (relative to `repo`), parses.
    fn parse_check(&self, repo: &Path, path: &str, content: &[u8]) -> Result<ParseCheckAnswer, TingError>;
    /// Tells Ting that `paths` (relative to `repo`) changed on disk.
    fn changed(&self, repo: &Path, paths: &[&str]) -> Result<ChangedAnswer, TingError>;
}
