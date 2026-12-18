use crate::parse_check_answer::ParseCheckAnswer;
use crate::parse::parse_parse_check;
use crate::process::LiveRunner;
use crate::process::parse_check_with;
use crate::ting_error::TingError;
use std::path::Path;

pub fn parse_check(repo: &Path, path: &str, content: &[u8]) -> Result<ParseCheckAnswer, TingError> {
    parse_check_with(&LiveRunner, repo, path, content, parse_parse_check)
}
