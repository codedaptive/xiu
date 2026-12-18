use crate::changed_answer::ChangedAnswer;
use crate::process::LiveRunner;
use crate::process::changed_with;
use crate::ting_error::TingError;
use std::path::Path;

pub fn changed(repo: &Path, paths: &[&str]) -> Result<ChangedAnswer, TingError> {
    changed_with(&LiveRunner, repo, paths)
}
