use crate::parse::parse_parse_check;
use crate::parse_check_answer::ParseCheckAnswer;
use crate::process::CctingRunner;
use crate::ting_error::TingError;
use std::path::Path;

pub(crate) fn parse_check_with(
    runner: &dyn CctingRunner,
    repo: &Path,
    path: &str,
    content: &[u8],
) -> Result<ParseCheckAnswer, TingError> {
    parse_parse_check(&runner.run(repo, "parse-check", &[path], Some(content))?)
}
