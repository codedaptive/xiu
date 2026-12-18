use crate::ccting_runner::CctingRunner;
use crate::parse_check_answer::ParseCheckAnswer;
use crate::parse_parse_check::parse_parse_check;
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
