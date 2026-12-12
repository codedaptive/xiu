// A3 `parse-check`: whether new content for a file parses.
use crate::parse_check_answer::ParseCheckAnswer;
use crate::parse_parse_check::parse_parse_check;
use crate::run_ccting::run_ccting;
use crate::ting_error::TingError;
use std::path::Path;

/// A3: whether `content`, as the new text of `path` (relative to `repo`), parses with the parser Ting indexes
/// with, and its syntax errors when it does not. Ting writes nothing and changes no index.
pub fn parse_check(repo: &Path, path: &str, content: &[u8]) -> Result<ParseCheckAnswer, TingError> {
    parse_parse_check(&run_ccting(repo, "parse-check", &[path], Some(content))?)
}
