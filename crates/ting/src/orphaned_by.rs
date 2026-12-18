use crate::live_runner::LiveRunner;
use crate::lookup::Lookup;
use crate::orphaned_by_answer::OrphanedByAnswer;
use crate::ting_error::TingError;
use crate::typed_calls_with::orphaned_by_with;
use std::path::Path;

pub fn orphaned_by(repo: &Path, ids: &[&str]) -> Result<Lookup<OrphanedByAnswer>, TingError> {
    orphaned_by_with(&LiveRunner, repo, ids)
}
