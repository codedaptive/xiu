use crate::live_runner::LiveRunner;
use crate::parse_check_answer::ParseCheckAnswer;
use crate::ting_error::TingError;
use crate::typed_calls_with::parse_check_with;
use std::path::Path;

pub fn parse_check(repo: &Path, path: &str, content: &[u8]) -> Result<ParseCheckAnswer, TingError> {
    parse_check_with(&LiveRunner, repo, path, content)
}
