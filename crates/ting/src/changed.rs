use crate::changed_answer::ChangedAnswer;
use crate::live_runner::LiveRunner;
use crate::ting_error::TingError;
use crate::typed_calls_with::changed_with;
use std::path::Path;

pub fn changed(repo: &Path, paths: &[&str]) -> Result<ChangedAnswer, TingError> {
    changed_with(&LiveRunner, repo, paths)
}
